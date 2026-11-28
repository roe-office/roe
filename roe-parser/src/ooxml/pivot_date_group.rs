//! v340 C2: 透视表日期分组的纯函数(序列号 -> 年月日 -> groupItems 下标)。
//! 标签文字取自文件里的 groupItems,这里只算下标:0 与末项是哨兵,
//! 年 = 年份 - 起始年 + 1,季 = 1..4,月 = 1..12。仅支持 1900 日期系统。

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DateGroupBy {
    Years,
    Quarters,
    Months,
}

/// Excel 序列号(1900 系统)转 (年, 月, 日)。小数部分(时间)忽略。
/// 序列号小于 61(1900-03-01 之前,含 Excel 虚构的 1900-02-29)返回 None。
pub fn serial_to_ymd(serial: f64) -> Option<(i32, u32, u32)> {
    if !serial.is_finite() || serial < 61.0 {
        return None;
    }
    let days = serial.floor() as i64 - 25569; // 相对 1970-01-01
    // Howard Hinnant civil_from_days
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let year = if m <= 2 { y + 1 } else { y } as i32;
    Some((year, m, d))
}

/// 序列号在 groupItems 中的下标。Years 需要 start_year(rangePr startDate 的年份)。
pub fn group_item_index(by: DateGroupBy, serial: f64, start_year: i32) -> Option<usize> {
    let (y, m, _) = serial_to_ymd(serial)?;
    match by {
        DateGroupBy::Years => {
            let i = y - start_year + 1;
            if i >= 1 { Some(i as usize) } else { None }
        }
        DateGroupBy::Quarters => Some(((m - 1) / 3 + 1) as usize),
        DateGroupBy::Months => Some(m as usize),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serial_to_ymd_known_dates() {
        assert_eq!(serial_to_ymd(42005.0), Some((2015, 1, 1)));
        assert_eq!(serial_to_ymd(42009.0), Some((2015, 1, 5)));
        assert_eq!(serial_to_ymd(42375.0), Some((2016, 1, 6)));
        assert_eq!(serial_to_ymd(42429.0), Some((2016, 2, 29)));
        assert_eq!(serial_to_ymd(42735.0), Some((2016, 12, 31)));
        assert_eq!(serial_to_ymd(42736.0), Some((2017, 1, 1)));
        assert_eq!(serial_to_ymd(42941.0), Some((2017, 7, 25)));
        assert_eq!(serial_to_ymd(44927.0), Some((2023, 1, 1)));
    }

    #[test]
    fn serial_to_ymd_ignores_time_and_rejects_early() {
        assert_eq!(serial_to_ymd(42375.75), Some((2016, 1, 6)));
        assert_eq!(serial_to_ymd(-1.0), None);
        assert_eq!(serial_to_ymd(60.0), None);
    }

    #[test]
    fn group_index_years_match_forum_sample() {
        // forum-mso-de-104083: 起始年 2015,groupItems = [<, 2015, 2016, 2017, >]
        assert_eq!(group_item_index(DateGroupBy::Years, 42009.0, 2015), Some(1));
        assert_eq!(group_item_index(DateGroupBy::Years, 42375.0, 2015), Some(2));
        assert_eq!(group_item_index(DateGroupBy::Years, 42941.0, 2015), Some(3));
    }

    #[test]
    fn group_index_quarters_and_months() {
        assert_eq!(group_item_index(DateGroupBy::Months, 42375.0, 2015), Some(1)); // 2016-01 Jan
        assert_eq!(group_item_index(DateGroupBy::Months, 42429.0, 2015), Some(2)); // 2016-02 Feb
        assert_eq!(group_item_index(DateGroupBy::Months, 42735.0, 2015), Some(12)); // 2016-12 Dez
        assert_eq!(group_item_index(DateGroupBy::Quarters, 42375.0, 2015), Some(1));
        assert_eq!(group_item_index(DateGroupBy::Quarters, 42941.0, 2015), Some(3)); // 2017-07
        assert_eq!(group_item_index(DateGroupBy::Quarters, 42735.0, 2015), Some(4)); // 2016-12
    }
}

// ---------------------------------------------------------------- 缓存定义里的 fieldGroup

/// 缓存定义里一个带 fieldGroup 的 cacheField(日期分组字段)。
#[derive(Debug, Clone, PartialEq)]
pub struct CacheFieldGroup {
    /// cacheField 在缓存定义中的下标(0 起)
    pub index: usize,
    pub name: String,
    /// fieldGroup@base:派生自哪个 cacheField 下标
    pub base: Option<usize>,
    /// fieldGroup@par:父分组字段的下标(嵌套分组时出现)
    pub par: Option<usize>,
    /// rangePr@groupBy:years/quarters/months/days/...
    pub group_by: String,
    /// rangePr@startDate 原文,如 2015-01-05T00:00:00
    pub start_date: String,
    /// groupItems 的文本(已反转义),下标 0 与末项是哨兵
    pub items: Vec<String>,
}

impl CacheFieldGroup {
    /// startDate 的年份,如 2015。
    pub fn start_year(&self) -> Option<i32> {
        self.start_date.get(0..4).and_then(|s| s.parse::<i32>().ok())
    }
}

/// 读取缓存定义里全部带 fieldGroup 的字段(按 cacheField 顺序)。
pub fn parse_cache_field_groups(xml: &str) -> Vec<CacheFieldGroup> {
    use quick_xml::events::Event;
    use quick_xml::Reader;

    fn attr(e: &quick_xml::events::BytesStart, key: &[u8]) -> Option<String> {
        e.attributes().filter_map(|a| a.ok()).find(|a| a.key.as_ref() == key).map(|a| {
            a.unescape_value()
                .map(|c| c.into_owned())
                .unwrap_or_else(|_| String::from_utf8_lossy(&a.value).into_owned())
        })
    }

    let mut out: Vec<CacheFieldGroup> = Vec::new();
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);
    let mut next_index: usize = 0;
    let mut cur: Option<CacheFieldGroup> = None; // 当前 cacheField 的候选
    let mut has_group = false;
    let mut in_group_items = false;
    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) | Ok(Event::Empty(e)) => match e.name().as_ref() {
                b"cacheField" => {
                    cur = Some(CacheFieldGroup {
                        index: next_index,
                        name: attr(&e, b"name").unwrap_or_default(),
                        base: None,
                        par: None,
                        group_by: String::new(),
                        start_date: String::new(),
                        items: Vec::new(),
                    });
                    has_group = false;
                    in_group_items = false;
                    next_index += 1;
                }
                b"fieldGroup" => {
                    if let Some(c) = cur.as_mut() {
                        has_group = true;
                        c.base = attr(&e, b"base").and_then(|v| v.parse().ok());
                        c.par = attr(&e, b"par").and_then(|v| v.parse().ok());
                    }
                }
                b"rangePr" if has_group => {
                    if let Some(c) = cur.as_mut() {
                        c.group_by = attr(&e, b"groupBy").unwrap_or_default();
                        c.start_date = attr(&e, b"startDate").unwrap_or_default();
                    }
                }
                b"groupItems" if has_group => {
                    in_group_items = true;
                }
                b"s" if in_group_items => {
                    if let Some(c) = cur.as_mut() {
                        c.items.push(attr(&e, b"v").unwrap_or_default());
                    }
                }
                _ => {}
            },
            Ok(Event::End(e)) => match e.name().as_ref() {
                b"groupItems" => in_group_items = false,
                b"cacheField" => {
                    if let Some(c) = cur.take() {
                        if has_group {
                            out.push(c);
                        }
                    }
                    has_group = false;
                    in_group_items = false;
                }
                _ => {}
            },
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
    }
    out
}

/// v354: pivotField 下标 -> 非隐藏 item 的 x 列表(仅收录至少有一个 h="1" 项的字段;t="default" 不算)。
pub fn parse_pivot_visible_item_indices(xml: &str) -> std::collections::HashMap<usize, Vec<usize>> {
    use quick_xml::events::Event;
    use quick_xml::Reader;

    let mut out: std::collections::HashMap<usize, Vec<usize>> = std::collections::HashMap::new();
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);
    let mut in_fields = false;
    let mut in_items = false;
    let mut idx: usize = 0;
    let mut visible: Vec<usize> = Vec::new();
    let mut any_hidden = false;
    loop {
        let ev = reader.read_event();
        let is_empty_ev = matches!(ev, Ok(Event::Empty(_)));
        match ev {
            Ok(Event::Start(e)) | Ok(Event::Empty(e)) => {
                let get = |k: &[u8]| -> Option<String> {
                    e.attributes().filter_map(|a| a.ok()).find(|a| a.key.as_ref() == k)
                        .map(|a| String::from_utf8_lossy(&a.value).into_owned())
                };
                match e.name().as_ref() {
                    b"pivotFields" => { in_fields = true; idx = 0; }
                    b"pivotField" if in_fields => {
                        visible.clear();
                        any_hidden = false;
                        if is_empty_ev { idx += 1; }
                    }
                    b"items" if in_fields => { in_items = true; }
                    b"item" if in_items => {
                        if get(b"t").is_none() {
                            if let Some(x) = get(b"x").and_then(|v| v.parse::<usize>().ok()) {
                                if get(b"h").as_deref() == Some("1") { any_hidden = true; } else { visible.push(x); }
                            }
                        }
                    }
                    _ => {}
                }
            }
            Ok(Event::End(e)) => match e.name().as_ref() {
                b"items" => in_items = false,
                b"pivotField" if in_fields => {
                    if any_hidden { out.insert(idx, std::mem::take(&mut visible)); }
                    visible.clear();
                    any_hidden = false;
                    idx += 1;
                }
                b"pivotFields" => in_fields = false,
                _ => {}
            },
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
    }
    out
}

#[cfg(test)]
mod group_parse_tests {
    use super::*;

    const XML: &str = r#"<pivotCacheDefinition><cacheFields count="6">
<cacheField name="Datum" numFmtId="14"><sharedItems/><fieldGroup par="5" base="0"><rangePr groupBy="months" startDate="2015-01-05T00:00:00" endDate="2017-07-25T00:00:00"/><groupItems count="14"><s v="&lt;05.01.2015"/><s v="Jan"/><s v="Feb"/><s v="Mrz"/><s v="Apr"/><s v="Mai"/><s v="Jun"/><s v="Jul"/><s v="Aug"/><s v="Sep"/><s v="Okt"/><s v="Nov"/><s v="Dez"/><s v="&gt;25.07.2017"/></groupItems></fieldGroup></cacheField>
<cacheField name="Menge" numFmtId="164"><sharedItems containsNumber="1" minValue="1" maxValue="244000"/></cacheField>
<cacheField name="Beleg/Position" numFmtId="49"><sharedItems/></cacheField>
<cacheField name="KW" numFmtId="165"><sharedItems containsNumber="1" count="2"><n v="2"/><n v="3"/></sharedItems></cacheField>
<cacheField name="Quartale" numFmtId="0" databaseField="0"><fieldGroup base="0"><rangePr groupBy="quarters" startDate="2015-01-05T00:00:00" endDate="2017-07-25T00:00:00"/><groupItems count="6"><s v="&lt;05.01.2015"/><s v="Qrtl1"/><s v="Qrtl2"/><s v="Qrtl3"/><s v="Qrtl4"/><s v="&gt;25.07.2017"/></groupItems></fieldGroup></cacheField>
<cacheField name="Jahre" numFmtId="0" databaseField="0"><fieldGroup base="0"><rangePr groupBy="years" startDate="2015-01-05T00:00:00" endDate="2017-07-25T00:00:00"/><groupItems count="5"><s v="&lt;05.01.2015"/><s v="2015"/><s v="2016"/><s v="2017"/><s v="&gt;25.07.2017"/></groupItems></fieldGroup></cacheField>
</cacheFields></pivotCacheDefinition>"#;

    #[test]
    fn parses_three_groups_from_forum_like_xml() {
        let g = parse_cache_field_groups(XML);
        assert_eq!(g.len(), 3);

        assert_eq!(g[0].index, 0);
        assert_eq!(g[0].name, "Datum");
        assert_eq!(g[0].base, Some(0));
        assert_eq!(g[0].par, Some(5));
        assert_eq!(g[0].group_by, "months");
        assert_eq!(g[0].items.len(), 14);
        assert_eq!(g[0].items[0], "<05.01.2015");
        assert_eq!(g[0].items[3], "Mrz");

        assert_eq!(g[1].index, 4);
        assert_eq!(g[1].name, "Quartale");
        assert_eq!(g[1].par, None);
        assert_eq!(g[1].group_by, "quarters");

        assert_eq!(g[2].index, 5);
        assert_eq!(g[2].name, "Jahre");
        assert_eq!(g[2].group_by, "years");
        assert_eq!(g[2].start_year(), Some(2015));
        assert_eq!(g[2].items, vec!["<05.01.2015", "2015", "2016", "2017", ">25.07.2017"]);
    }
}

// ---------------------------------------------------------------- 折叠字段(sd="0")

/// 返回 pivotTable 里"全折叠"的字段名:该 pivotField 有非 default 的 item,且全部带 sd="0"。
/// pivotField 的顺序与 cacheField(field_names)一一对应。
pub fn collapsed_field_names(xml: &str, field_names: &[String]) -> std::collections::HashSet<String> {
    use quick_xml::events::Event;
    use quick_xml::Reader;

    let mut out = std::collections::HashSet::new();
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);
    let mut idx: usize = 0; // 当前 pivotField 下标
    let mut in_field = false;
    let mut total = 0usize;
    let mut collapsed = 0usize;
    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) => match e.name().as_ref() {
                b"pivotField" => { in_field = true; total = 0; collapsed = 0; }
                b"item" if in_field => {}
                _ => {}
            },
            Ok(Event::Empty(e)) => match e.name().as_ref() {
                b"pivotField" => { idx += 1; } // 无 items,不算折叠
                b"item" if in_field => {
                    let mut is_default = false;
                    let mut sd0 = false;
                    for a in e.attributes().filter_map(|a| a.ok()) {
                        let key = a.key.as_ref();
                        if key == b"t" && a.value.as_ref() == b"default" { is_default = true; }
                        if key == b"sd" && a.value.as_ref() == b"0" { sd0 = true; }
                    }
                    if !is_default {
                        total += 1;
                        if sd0 { collapsed += 1; }
                    }
                }
                _ => {}
            },
            Ok(Event::End(e)) => {
                if e.name().as_ref() == b"pivotField" {
                    if total > 0 && total == collapsed {
                        if let Some(n) = field_names.get(idx) { out.insert(n.clone()); }
                    }
                    idx += 1;
                    in_field = false;
                }
            }
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
    }
    out
}

/// 列字段按声明顺序展开,遇到第一个全折叠字段即停(含该字段本身)。
pub fn truncate_cols_after_collapsed(cols: &[String], collapsed: &std::collections::HashSet<String>) -> Vec<String> {
    let mut out = Vec::new();
    for c in cols {
        out.push(c.clone());
        if collapsed.contains(c) { break; }
    }
    out
}

#[cfg(test)]
mod collapse_tests {
    use super::*;
    use std::collections::HashSet;

    const PT: &str = r#"<pivotTableDefinition><pivotFields count="6">
<pivotField axis="axisCol" numFmtId="14" showAll="0"><items count="3"><item x="0"/><item x="1"/><item t="default"/></items></pivotField>
<pivotField dataField="1" numFmtId="164" showAll="0"/>
<pivotField showAll="0"/>
<pivotField axis="axisRow" numFmtId="165" showAll="0"><items count="3"><item x="1"/><item x="0"/><item t="default"/></items></pivotField>
<pivotField axis="axisCol" showAll="0"><items count="3"><item sd="0" x="0"/><item sd="0" x="1"/><item t="default"/></items></pivotField>
<pivotField axis="axisCol" showAll="0"><items count="3"><item sd="0" x="0"/><item sd="0" x="1"/><item t="default"/></items></pivotField>
</pivotFields></pivotTableDefinition>"#;

    fn names() -> Vec<String> {
        ["Datum", "Menge", "Beleg/Position", "KW", "Quartale", "Jahre"].iter().map(|s| s.to_string()).collect()
    }
    fn v(xs: &[&str]) -> Vec<String> { xs.iter().map(|s| s.to_string()).collect() }
    fn set(xs: &[&str]) -> HashSet<String> { xs.iter().map(|s| s.to_string()).collect() }

    #[test]
    fn collapsed_names_from_forum_like_xml() {
        assert_eq!(collapsed_field_names(PT, &names()), set(&["Quartale", "Jahre"]));
    }

    #[test]
    fn truncate_stops_after_first_collapsed() {
        let c = set(&["Quartale", "Jahre"]);
        assert_eq!(truncate_cols_after_collapsed(&v(&["Jahre", "Quartale", "Datum"]), &c), v(&["Jahre"]));
        assert_eq!(truncate_cols_after_collapsed(&v(&["Datum"]), &c), v(&["Datum"]));
        assert_eq!(truncate_cols_after_collapsed(&v(&["Datum", "Jahre", "Quartale"]), &c), v(&["Datum", "Jahre"]));
        assert_eq!(truncate_cols_after_collapsed(&v(&["A", "B"]), &HashSet::new()), v(&["A", "B"]));
    }
}

// ---------------------------------------------------------------- 派生列登记

/// 需要在重算前补进源数据的派生列(源表没有该列,由 base 日期列派生)。
#[derive(Debug, Clone, PartialEq)]
pub struct DerivedDateCol {
    /// 列名(cacheField 的 name,如 Jahre)
    pub name: String,
    /// base 日期列在源区域内的列偏移(0 起)
    pub base_index: usize,
    /// 目前只支持 "years"
    pub group_by: String,
}
