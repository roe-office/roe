//! v405 E: <p:txStyles> 字符串级读写(title/body/other × lvl1..9 的 sz/b/i/字体/颜色/algn)。
//! 以 MasterSlide.tx_styles_xml 为唯一真源,不引入新结构;writer 原样写出该字符串。
//! 注意:渲染继承值在解析期固化进 shape,改本字符串只影响保存后重开,会话内同步由上层负责。

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TxCat { Title, Body, Other }

impl TxCat {
    fn tag(self) -> &'static str {
        match self {
            TxCat::Title => "p:titleStyle",
            TxCat::Body => "p:bodyStyle",
            TxCat::Other => "p:otherStyle",
        }
    }
}

/// 读:各字段为该级 defRPr/lvlNpPr 上显式写的值。写:Some 才改,None 保持原样。
/// color: "RRGGBB"(srgbClr)或 "@tx1"(schemeClr);sz 单位 pt。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LevelStyle {
    pub sz: Option<f32>,
    pub b: Option<bool>,
    pub i: Option<bool>,
    pub font: Option<String>,
    pub color: Option<String>,
    pub algn: Option<String>,
}

struct Elem {
    start: usize,
    end: usize,
    open_end: usize,
    close_start: usize,
    self_closing: bool,
}

fn find_elem(s: &str, name: &str, from: usize) -> Option<Elem> {
    let pat = format!("<{}", name);
    let mut pos = from;
    loop {
        let i = s.get(pos..)?.find(&pat)? + pos;
        let after = i + pat.len();
        let c = s[after..].chars().next()?;
        if c == ' ' || c == '>' || c == '/' || c == '\n' || c == '\t' || c == '\r' {
            let gt = s[after..].find('>')? + after;
            if s.as_bytes()[gt - 1] == b'/' {
                return Some(Elem { start: i, open_end: gt + 1, close_start: gt + 1, end: gt + 1, self_closing: true });
            }
            let close = format!("</{}>", name);
            let cs = s[gt + 1..].find(&close)? + gt + 1;
            return Some(Elem { start: i, open_end: gt + 1, close_start: cs, end: cs + close.len(), self_closing: false });
        }
        pos = after;
    }
}

/// 找到元素;若是自闭合则展开成 <x ...></x>,返回展开后的元素
fn open_elem(s: &mut String, name: &str, from: usize) -> Option<Elem> {
    let e = find_elem(s, name, from)?;
    if !e.self_closing {
        return Some(e);
    }
    let open = s[e.start..e.open_end].to_string();
    let trimmed = open.trim_end_matches("/>").trim_end();
    let new = format!("{}></{}>", trimmed, name);
    s.replace_range(e.start..e.end, &new);
    find_elem(s, name, e.start)
}

/// 在 [from,limit) 内找 name;没有则插入空元素(位置:before 里最靠前者之前,否则 limit 处)
fn ensure(s: &mut String, name: &str, from: usize, limit: usize, before: &[&str]) -> Option<Elem> {
    if let Some(e) = find_elem(s, name, from) {
        if e.start < limit {
            return open_elem(s, name, from);
        }
    }
    let mut at = limit;
    for b in before {
        if let Some(e) = find_elem(s, b, from) {
            if e.start < at {
                at = e.start;
            }
        }
    }
    let ins = format!("<{n}></{n}>", n = name);
    s.insert_str(at, &ins);
    find_elem(s, name, at)
}

fn get_attr(tag: &str, name: &str) -> Option<String> {
    let pat = format!(" {}=\"", name);
    let i = tag.find(&pat)? + pat.len();
    let j = tag[i..].find('"')? + i;
    Some(tag[i..j].to_string())
}

fn set_attr(tag: &str, name: &str, val: &str) -> String {
    let pat = format!(" {}=\"", name);
    if let Some(i) = tag.find(&pat) {
        let vs = i + pat.len();
        if let Some(j) = tag[vs..].find('"') {
            return format!("{}{}{}", &tag[..vs], val, &tag[vs + j..]);
        }
    }
    let body = &tag[1..];
    let k = body.find(|c: char| c.is_whitespace() || c == '>' || c == '/').unwrap_or(body.len());
    format!("{} {}=\"{}\"{}", &tag[..1 + k], name, val, &tag[1 + k..])
}

fn xml_esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn lvl_name(n: u8) -> String {
    format!("a:lvl{}pPr", n)
}

/// defRPr 的这些子元素内部也会出现 solidFill 等,顶层查找时要跳过
const NEST: &[&str] = &["a:ln", "a:uFill", "a:highlight", "a:effectLst", "a:effectDag"];

fn inside_any(s: &str, pos: usize) -> bool {
    for n in NEST {
        let mut from = 0;
        while let Some(e) = find_elem(s, n, from) {
            if e.start >= pos {
                break;
            }
            if pos < e.end {
                return true;
            }
            from = e.end;
        }
    }
    false
}

fn find_top(s: &str, name: &str) -> Option<Elem> {
    let mut from = 0;
    while let Some(e) = find_elem(s, name, from) {
        if !inside_any(s, e.start) {
            return Some(e);
        }
        from = e.end;
    }
    None
}

fn first_pos(s: &str, names: &[&str]) -> Option<usize> {
    names.iter().filter_map(|n| find_elem(s, n, 0).map(|e| e.start)).min()
}

fn remove_top_fills(inner: &mut String) {
    for nm in ["a:solidFill", "a:noFill", "a:gradFill", "a:pattFill", "a:blipFill", "a:grpFill"] {
        while let Some(e) = find_top(inner, nm) {
            inner.replace_range(e.start..e.end, "");
        }
    }
}

pub fn read_level(xml: &str, cat: TxCat, lvl: u8) -> LevelStyle {
    let mut out = LevelStyle::default();
    let Some(c) = find_elem(xml, cat.tag(), 0) else { return out };
    if c.self_closing {
        return out;
    }
    let inner = &xml[c.open_end..c.close_start];
    let Some(l) = find_elem(inner, &lvl_name(lvl), 0) else { return out };
    out.algn = get_attr(&inner[l.start..l.open_end], "algn");
    if l.self_closing {
        return out;
    }
    let linner = &inner[l.open_end..l.close_start];
    let Some(d) = find_elem(linner, "a:defRPr", 0) else { return out };
    let dtag = &linner[d.start..d.open_end];
    out.sz = get_attr(dtag, "sz").and_then(|v| v.parse::<f32>().ok()).map(|v| v / 100.0);
    out.b = get_attr(dtag, "b").map(|v| v == "1" || v == "true");
    out.i = get_attr(dtag, "i").map(|v| v == "1" || v == "true");
    if !d.self_closing {
        let dinner = &linner[d.open_end..d.close_start];
        if let Some(sf) = find_top(dinner, "a:solidFill") {
            if !sf.self_closing {
                let si = &dinner[sf.open_end..sf.close_start];
                if let Some(x) = find_elem(si, "a:srgbClr", 0) {
                    out.color = get_attr(&si[x.start..x.open_end], "val");
                } else if let Some(x) = find_elem(si, "a:schemeClr", 0) {
                    out.color = get_attr(&si[x.start..x.open_end], "val").map(|v| format!("@{}", v));
                }
            }
        }
        if let Some(f) = find_elem(dinner, "a:latin", 0) {
            out.font = get_attr(&dinner[f.start..f.open_end], "typeface");
        }
    }
    out
}

fn patch_def(def: &str, p: &LevelStyle) -> Option<String> {
    let mut t = def.to_string();
    let e = open_elem(&mut t, "a:defRPr", 0)?;
    let mut otag = t[e.start..e.open_end].to_string();
    if let Some(v) = p.sz {
        otag = set_attr(&otag, "sz", &format!("{}", (v * 100.0).round() as i32));
    }
    if let Some(v) = p.b {
        otag = set_attr(&otag, "b", if v { "1" } else { "0" });
    }
    if let Some(v) = p.i {
        otag = set_attr(&otag, "i", if v { "1" } else { "0" });
    }
    let mut inner = t[e.open_end..e.close_start].to_string();
    if let Some(col) = &p.color {
        let fill = if let Some(sch) = col.strip_prefix('@') {
            format!("<a:solidFill><a:schemeClr val=\"{}\"/></a:solidFill>", xml_esc(sch))
        } else {
            format!("<a:solidFill><a:srgbClr val=\"{}\"/></a:solidFill>", xml_esc(&col.to_uppercase()))
        };
        remove_top_fills(&mut inner);
        let at = first_pos(&inner, &[
            "a:effectLst", "a:effectDag", "a:highlight", "a:uLnTx", "a:uLn", "a:uFillTx", "a:uFill",
            "a:latin", "a:ea", "a:cs", "a:sym", "a:hlinkClick", "a:hlinkMouseOver", "a:rtl", "a:extLst",
        ]).unwrap_or(inner.len());
        inner.insert_str(at, &fill);
    }
    if let Some(f) = &p.font {
        if let Some(x) = find_elem(&inner, "a:latin", 0) {
            inner.replace_range(x.start..x.end, "");
        }
        let at = first_pos(&inner, &[
            "a:ea", "a:cs", "a:sym", "a:hlinkClick", "a:hlinkMouseOver", "a:rtl", "a:extLst",
        ]).unwrap_or(inner.len());
        inner.insert_str(at, &format!("<a:latin typeface=\"{}\"/>", xml_esc(f)));
    }
    Some(format!("{}{}</a:defRPr>", otag, inner))
}

/// 改某类别某级(lvl 1..=9)。类别不存在、xml 无该类别返回 None。
pub fn set_level(xml: &str, cat: TxCat, lvl: u8, p: &LevelStyle) -> Option<String> {
    if !(1..=9).contains(&lvl) {
        return None;
    }
    let mut s = xml.to_string();
    let c = open_elem(&mut s, cat.tag(), 0)?;
    let lname = lvl_name(lvl);
    let mut before: Vec<String> = ((lvl + 1)..=9).map(lvl_name).collect();
    before.push("a:extLst".to_string());
    let bref: Vec<&str> = before.iter().map(|x| x.as_str()).collect();
    let l = ensure(&mut s, &lname, c.open_end, c.close_start, &bref)?;
    if let Some(a) = &p.algn {
        let otag = s[l.start..l.open_end].to_string();
        let n = set_attr(&otag, "algn", a);
        if n != otag {
            s.replace_range(l.start..l.open_end, &n);
        }
    }
    let need_def = p.sz.is_some() || p.b.is_some() || p.i.is_some() || p.font.is_some() || p.color.is_some();
    if need_def {
        let c = find_elem(&s, cat.tag(), 0)?;
        let l = find_elem(&s, &lname, c.open_end)?;
        let d = ensure(&mut s, "a:defRPr", l.open_end, l.close_start, &["a:extLst"])?;
        let nd = patch_def(&s[d.start..d.end], p)?;
        s.replace_range(d.start..d.end, &nd);
    }
    Some(s)
}

/// xml 为 None(默认模板)或不含 txStyles 时,以 Office 默认 txStyles 为底再改。
pub fn set_level_or_default(xml: Option<&str>, cat: TxCat, lvl: u8, p: &LevelStyle) -> Option<String> {
    let base = match xml {
        Some(x) if x.contains("<p:txStyles") => x.to_string(),
        _ => default_tx_styles_xml(),
    };
    set_level(&base, cat, lvl, p)
}

/// Office 默认 txStyles(标题 44pt;正文 28/24/20/18...;other 18pt)。
pub fn default_tx_styles_xml() -> String {
    let mut s = String::from("<p:txStyles>");
    s.push_str(r#"<p:titleStyle><a:lvl1pPr algn="l" defTabSz="914400" rtl="0" eaLnBrk="1" latinLnBrk="0" hangingPunct="1"><a:lnSpc><a:spcPct val="90000"/></a:lnSpc><a:spcBef><a:spcPct val="0"/></a:spcBef><a:buNone/><a:defRPr sz="4400" kern="1200"><a:solidFill><a:schemeClr val="tx1"/></a:solidFill><a:latin typeface="+mj-lt"/><a:ea typeface="+mj-ea"/><a:cs typeface="+mj-cs"/></a:defRPr></a:lvl1pPr></p:titleStyle>"#);
    s.push_str("<p:bodyStyle>");
    let szs = [2800, 2400, 2000, 1800, 1800, 1800, 1800, 1800, 1800];
    for n in 1..=9usize {
        let marl = 228600 + (n - 1) * 457200;
        let bef = if n == 1 { 1000 } else { 500 };
        s.push_str(&format!(
            r#"<a:lvl{n}pPr marL="{marl}" indent="-228600" algn="l" defTabSz="914400" rtl="0" eaLnBrk="1" latinLnBrk="0" hangingPunct="1"><a:lnSpc><a:spcPct val="90000"/></a:lnSpc><a:spcBef><a:spcPts val="{bef}"/></a:spcBef><a:buFont typeface="Arial" panose="020B0604020202020204" pitchFamily="34" charset="0"/><a:buChar char="•"/><a:defRPr sz="{sz}" kern="1200"><a:solidFill><a:schemeClr val="tx1"/></a:solidFill><a:latin typeface="+mn-lt"/><a:ea typeface="+mn-ea"/><a:cs typeface="+mn-cs"/></a:defRPr></a:lvl{n}pPr>"#,
            n = n, marl = marl, bef = bef, sz = szs[n - 1]
        ));
    }
    s.push_str("</p:bodyStyle>");
    s.push_str(r#"<p:otherStyle><a:defPPr><a:defRPr lang="en-US"/></a:defPPr>"#);
    for n in 1..=9usize {
        let marl = (n - 1) * 457200;
        s.push_str(&format!(
            r#"<a:lvl{n}pPr marL="{marl}" algn="l" defTabSz="914400" rtl="0" eaLnBrk="1" latinLnBrk="0" hangingPunct="1"><a:defRPr sz="1800" kern="1200"><a:solidFill><a:schemeClr val="tx1"/></a:solidFill><a:latin typeface="+mn-lt"/><a:ea typeface="+mn-ea"/><a:cs typeface="+mn-cs"/></a:defRPr></a:lvl{n}pPr>"#,
            n = n, marl = marl
        ));
    }
    s.push_str("</p:otherStyle></p:txStyles>");
    s
}

#[cfg(test)]
mod tests_v405_txstyles {
    use super::*;

    #[test]
    fn v405_tx_read_default() {
        let x = default_tx_styles_xml();
        let t = read_level(&x, TxCat::Title, 1);
        assert_eq!(t.sz, Some(44.0));
        assert_eq!(t.algn.as_deref(), Some("l"));
        assert_eq!(t.color.as_deref(), Some("@tx1"));
        assert_eq!(t.font.as_deref(), Some("+mj-lt"));
        assert_eq!(t.b, None);
        assert_eq!(read_level(&x, TxCat::Body, 2).sz, Some(24.0));
        assert_eq!(read_level(&x, TxCat::Other, 1).sz, Some(18.0));
    }

    #[test]
    fn v405_tx_set_existing() {
        let x = default_tx_styles_xml();
        let p = LevelStyle {
            sz: Some(60.0), b: Some(true), i: Some(false),
            font: Some("Arial".into()), color: Some("ff0000".into()), algn: Some("ctr".into()),
        };
        let y = set_level(&x, TxCat::Title, 1, &p).expect("set 失败");
        let r = read_level(&y, TxCat::Title, 1);
        assert_eq!(r.sz, Some(60.0));
        assert_eq!(r.b, Some(true));
        assert_eq!(r.i, Some(false));
        assert_eq!(r.font.as_deref(), Some("Arial"));
        assert_eq!(r.color.as_deref(), Some("FF0000"));
        assert_eq!(r.algn.as_deref(), Some("ctr"));
        assert!(y.contains("<a:ea typeface=\"+mj-ea\"/>"), "ea 应保留");
        assert_eq!(y.matches("<a:latin").count(), x.matches("<a:latin").count(), "latin 应替换而非追加");
        assert_eq!(y.matches("<a:solidFill>").count(), x.matches("<a:solidFill>").count(), "solidFill 应替换而非追加");
        assert_eq!(read_level(&y, TxCat::Body, 1), read_level(&x, TxCat::Body, 1), "其他类别不应变");
    }

    #[test]
    fn v405_tx_set_missing_and_order() {
        let x = "<p:txStyles><p:titleStyle/><p:bodyStyle/><p:otherStyle/></p:txStyles>";
        let p5 = LevelStyle { sz: Some(20.0), ..Default::default() };
        let y = set_level(x, TxCat::Body, 5, &p5).expect("set lvl5");
        let p2 = LevelStyle { sz: Some(24.0), algn: Some("r".into()), ..Default::default() };
        let z = set_level(&y, TxCat::Body, 2, &p2).expect("set lvl2");
        assert!(z.find("a:lvl2pPr").unwrap() < z.find("a:lvl5pPr").unwrap(), "级别顺序错: {z}");
        assert_eq!(read_level(&z, TxCat::Body, 5).sz, Some(20.0));
        let r2 = read_level(&z, TxCat::Body, 2);
        assert_eq!(r2.sz, Some(24.0));
        assert_eq!(r2.algn.as_deref(), Some("r"));
        assert!(z.contains("<p:titleStyle/>"), "未触及的类别保持原样");
    }

    #[test]
    fn v405_tx_color_skips_nested_ln() {
        let x = "<p:txStyles><p:titleStyle><a:lvl1pPr><a:defRPr sz=\"4400\"><a:ln><a:solidFill><a:srgbClr val=\"00FF00\"/></a:solidFill></a:ln></a:defRPr></a:lvl1pPr></p:titleStyle><p:bodyStyle/><p:otherStyle/></p:txStyles>";
        assert_eq!(read_level(x, TxCat::Title, 1).color, None, "ln 内的填充不是文字颜色");
        let p = LevelStyle { color: Some("FF0000".into()), ..Default::default() };
        let y = set_level(x, TxCat::Title, 1, &p).expect("set");
        assert!(y.contains("<a:ln><a:solidFill><a:srgbClr val=\"00FF00\"/></a:solidFill></a:ln>"), "ln 内填充应保留");
        assert_eq!(read_level(&y, TxCat::Title, 1).color.as_deref(), Some("FF0000"));
    }

    #[test]
    fn v405_tx_none_cases() {
        assert!(set_level("<p:txStyles/>", TxCat::Body, 1, &LevelStyle::default()).is_none());
        assert!(set_level(&default_tx_styles_xml(), TxCat::Body, 10, &LevelStyle::default()).is_none());
        let p = LevelStyle { sz: Some(30.0), ..Default::default() };
        let y = set_level_or_default(None, TxCat::Body, 1, &p).expect("default 底");
        assert_eq!(read_level(&y, TxCat::Body, 1).sz, Some(30.0));
    }
}
