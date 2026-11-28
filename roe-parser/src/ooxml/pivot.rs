//! xlsx 透视表解析：pivotTable.xml + pivotCacheDefinition.xml → PivotMeta

use quick_xml::events::Event;
use quick_xml::Reader;
use roe_model::calc::{PivotFieldDef, PivotMeta};
use crate::pivot_expand::{expand_to_tree, CompressedItem};

/// 从 pivotCacheDefinition XML 读取字段名和 sharedItems
/// 返回 (field_names, shared_items)：
///   field_names[i] = 第 i 个字段的名称
///   shared_items[i] = 第 i 个字段的取值字符串列表
pub fn parse_cache_definition(xml: &str) -> (Vec<String>, Vec<Vec<String>>) {
    let (field_names, shared_items, _source_sheet, _source_ref) = parse_cache_definition_full(xml);
    (field_names, shared_items)
}

/// v350: 扫描 pivotCacheDefinition,返回 sharedItems 带 containsDate="1" 的 cacheField 名。
pub fn parse_cache_date_fields(xml: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);
    let mut cur = String::new();
    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) | Ok(Event::Empty(e)) => {
                let name = e.name().as_ref().to_vec();
                if name == b"cacheField" {
                    cur = e.attributes().filter_map(|a| a.ok())
                        .find(|a| a.key.as_ref() == b"name")
                        .map(|a| String::from_utf8_lossy(&a.value).into_owned())
                        .unwrap_or_default();
                } else if name == b"fieldGroup" {
                    // 带分组(按年/月等)的字段显示分组项,不是日期,从日期字段名单剔除
                    out.retain(|x| *x != cur);
                } else if name == b"sharedItems" {
                    let is_date = e.attributes().filter_map(|a| a.ok())
                        .any(|a| a.key.as_ref() == b"containsDate" && (a.value.as_ref() == b"1" || a.value.as_ref() == b"true"));
                    if is_date && !cur.is_empty() && !out.contains(&cur) { out.push(cur.clone()); }
                }
            }
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
    }
    out
}

/// 完整版：额外返回数据源 sheet 名和范围（worksheetSource ref/sheet 属性）
pub fn parse_cache_definition_full(xml: &str) -> (Vec<String>, Vec<Vec<String>>, Option<String>, Option<String>) {
    let mut field_names: Vec<String> = Vec::new();
    let mut shared_items: Vec<Vec<String>> = Vec::new();
    let mut source_sheet: Option<String> = None;
    let mut source_ref: Option<String> = None;
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);
    let mut in_shared_items = false;
    let mut current: Vec<String> = Vec::new();
    let mut cur_name = String::new();

    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) | Ok(Event::Empty(e)) => {
                match e.name().as_ref() {
                    b"worksheetSource" => {
                        source_sheet = e.attributes()
                            .filter_map(|a| a.ok())
                            .find(|a| a.key.as_ref() == b"sheet")
                            .map(|a| String::from_utf8_lossy(&a.value).into_owned());
                        source_ref = e.attributes()
                            .filter_map(|a| a.ok())
                            .find(|a| a.key.as_ref() == b"ref")
                            .map(|a| String::from_utf8_lossy(&a.value).into_owned());
                    }
                    b"cacheField" => {
                        cur_name = e.attributes()
                            .filter_map(|a| a.ok())
                            .find(|a| a.key.as_ref() == b"name")
                            .map(|a| String::from_utf8_lossy(&a.value).into_owned())
                            .unwrap_or_default();
                        current = Vec::new();
                    }
                    b"sharedItems" => { in_shared_items = true; }
                    // ROOT-057修复：sharedItems 子项按值类型用不同标签名
                    // （s=字符串, n=数字, b=布尔, d=日期），此前只处理 <s>，
                    // 纯数字字段（如整数列）的 <n> 标签被忽略，导致该字段
                    // shared_items 为空，resolve_items 查值失败退化为 "[idx]" 占位符。
                    b"s" | b"n" | b"b" | b"d" if in_shared_items => {
                        let v = e.attributes()
                            .filter_map(|a| a.ok())
                            .find(|a| a.key.as_ref() == b"v")
                            .map(|a| String::from_utf8_lossy(&a.value).into_owned())
                            .unwrap_or_default();
                        current.push(v);
                    }
                    // ROOT-062: <m/> 表示该 sharedItems 位置是"空白/missing"值，没有 v 属性。
                    // 此前完全未处理该标签，导致该字段所有 sharedItems 的索引整体错位一位
                    // （例如 <m/><s v="a"/><s v="b"/>... 场景下，真正的空白位置被"a"顶替，
                    // pivotFields.items 里通过 x 索引指向该空白位置时，会错误显示为"a"）。
                    // 修复：push 空字符串占位，保持索引与文件中的物理顺序一致。
                    // 注意：这里必须用空字符串而非"(空白)"字面文案 —— roe-polars-bridge
                    // 的 compute_pivot_data_matrix 里 AnyValue::Null 转 row_path/col_path
                    // 字符串时用的也是 String::new()（见 anyvalue_to_display_string），
                    // 两边 key 必须逐字一致才能在 PivotDataMatrix 里查到值（ROOT-059 同类教训）。
                    // "(空白)"文案改在 tile.rs 渲染绘制文字时按需替换显示，不影响数据匹配。
                    b"m" if in_shared_items => {
                        current.push(String::new());
                    }
                    _ => {}
                }
            }
            Ok(Event::End(e)) => {
                match e.name().as_ref() {
                    b"sharedItems" => { in_shared_items = false; }
                    b"cacheField" => {
                        field_names.push(cur_name.clone());
                        shared_items.push(current.clone());
                        cur_name.clear();
                        current.clear();
                    }
                    _ => {}
                }
            }
            Ok(Event::Eof) => break,
            _ => {}
        }
    }
    (field_names, shared_items, source_sheet, source_ref)
}

/// 从 pivotTable XML 解析透视表结构，结合 cache_fields 构建 PivotMeta
/// 解析 xlsx cell ref 范围字符串（如 "A4:B8" 或 "A4"）的左上角坐标，
/// 返回 (row, col)，均为 0-indexed。解析失败返回 None。
fn parse_cell_ref_top_left(ref_str: &str) -> Option<(u32, u32)> {
    let first = ref_str.split(':').next()?;
    let mut col_part = String::new();
    let mut row_part = String::new();
    for ch in first.chars() {
        if ch.is_ascii_alphabetic() {
            col_part.push(ch.to_ascii_uppercase());
        } else if ch.is_ascii_digit() {
            row_part.push(ch);
        }
    }
    if col_part.is_empty() || row_part.is_empty() {
        return None;
    }
    let mut col: u32 = 0;
    for ch in col_part.chars() {
        col = col * 26 + (ch as u32 - 'A' as u32 + 1);
    }
    let col = col.saturating_sub(1);
    let row: u32 = row_part.parse().ok()?;
    let row = row.saturating_sub(1);
    Some((row, col))
}

fn parse_cell_ref_bottom_right(ref_str: &str) -> Option<(u32, u32)> {
    let last = ref_str.split(':').last()?;
    let mut col_part = String::new();
    let mut row_part = String::new();
    for ch in last.chars() {
        if ch.is_ascii_alphabetic() {
            col_part.push(ch.to_ascii_uppercase());
        } else if ch.is_ascii_digit() {
            row_part.push(ch);
        }
    }
    if col_part.is_empty() || row_part.is_empty() {
        return None;
    }
    let mut col: u32 = 0;
    for ch in col_part.chars() {
        col = col * 26 + (ch as u32 - 'A' as u32 + 1);
    }
    let col = col.saturating_sub(1);
    let row: u32 = row_part.parse().ok()?;
    let row = row.saturating_sub(1);
    Some((row, col))
}

/// v334 ROOT-142c: 公开 ref 解析(0-indexed),供 xlsx.rs 裁剪数据源。
pub fn parse_ref_top_left_pub(r: &str) -> Option<(u32, u32)> { parse_cell_ref_top_left(r) }
pub fn parse_ref_bottom_right_pub(r: &str) -> Option<(u32, u32)> { parse_cell_ref_bottom_right(r) }

/// v334 ROOT-142b: 取 pivotTableDefinition 根标签的 (dataOnRows, rowGrandTotals, colGrandTotals)。
/// 缺省值:dataOnRows=false,两个总计=true(与 OOXML 默认一致)。
pub fn parse_pivot_flags(xml: &str) -> (bool, bool, bool) {
    let Some(pos) = xml.find("<pivotTableDefinition") else { return (false, true, true) };
    let tail = &xml[pos..];
    let Some(end) = tail.find('>') else { return (false, true, true) };
    let tag = &tail[..end];
    let attr = |name: &str| -> Option<bool> {
        let key = format!(" {}=\"", name);
        let i = tag.find(&key)? + key.len();
        let v = &tag[i..];
        let v = &v[..v.find('"')?];
        Some(v == "1" || v == "true")
    };
    (
        attr("dataOnRows").unwrap_or(false),
        attr("rowGrandTotals").unwrap_or(true),
        attr("colGrandTotals").unwrap_or(true),
    )
}

/// v336 ROOT-142d: 取 (行小计开, 列小计开)。某方向至少有一个轴字段,且这些字段全部
/// defaultSubtotal="0" 时该方向小计关;其余(含缺省、混合情况)为开。
pub fn parse_pivot_subtotal_flags(xml: &str) -> (bool, bool) {
    let (mut row_n, mut row_off, mut col_n, mut col_off) = (0u32, 0u32, 0u32, 0u32);
    let mut rest = xml;
    while let Some(i) = rest.find("<pivotField ") {
        let tail = &rest[i..];
        let end = tail.find('>').unwrap_or(tail.len());
        let tag = &tail[..end];
        let off = tag.contains("defaultSubtotal=\"0\"") || tag.contains("defaultSubtotal=\"false\"");
        if tag.contains("axis=\"axisRow\"") {
            row_n += 1;
            if off { row_off += 1; }
        } else if tag.contains("axis=\"axisCol\"") {
            col_n += 1;
            if off { col_off += 1; }
        }
        rest = &tail[end..];
    }
    (!(row_n > 0 && row_off == row_n), !(col_n > 0 && col_off == col_n))
}

/// v351: 行字段逐层小计关闭掩码。第 k 位(k 按 rowFields 显示顺序,x=-2 数据字段占位不计层)
/// 为 1,表示该层字段 defaultSubtotal="0"(不画该层小计)。缺省为开(位为 0)。
pub fn parse_pivot_row_subtotal_off_mask(xml: &str) -> u64 {
    let mut off_by_idx: Vec<bool> = Vec::new();
    let mut rest = xml;
    while let Some(i) = rest.find("<pivotField ") {
        let tail = &rest[i..];
        let end = tail.find('>').unwrap_or(tail.len());
        let tag = &tail[..end];
        off_by_idx.push(tag.contains("defaultSubtotal=\"0\"") || tag.contains("defaultSubtotal=\"false\""));
        rest = &tail[end..];
    }
    let mut mask = 0u64;
    if let Some(p) = xml.find("<rowFields") {
        let seg = &xml[p..];
        let seg = seg.split("</rowFields>").next().unwrap_or(seg);
        let mut level = 0usize;
        let mut r = seg;
        while let Some(i) = r.find("<field ") {
            let tail = &r[i..];
            let end = tail.find('>').unwrap_or(tail.len());
            let tag = &tail[..end];
            r = &tail[end..];
            let x = tag.find("x=\"").and_then(|q| {
                let s = &tag[q + 3..];
                s.find('"').and_then(|e| s[..e].parse::<i32>().ok())
            });
            if let Some(v) = x {
                if v >= 0 {
                    if off_by_idx.get(v as usize).copied().unwrap_or(false) && level < 64 {
                        mask |= 1u64 << level;
                    }
                    level += 1;
                }
            }
        }
    }
    mask
}

/// v336 ROOT-142g: 所有行轴字段都带 x14 fillDownLabels="1" 时为 true(重复所有项目标签)。
pub fn parse_pivot_fill_down_labels(xml: &str) -> bool {
    let (mut n, mut on) = (0u32, 0u32);
    let mut it = xml.split("<pivotField ").skip(1);
    while let Some(seg) = it.next() {
        let head = seg.split('>').next().unwrap_or("");
        if !head.contains("axis=\"axisRow\"") { continue; }
        n += 1;
        let body = seg.split("</pivotField>").next().unwrap_or(seg);
        if body.contains("fillDownLabels=\"1\"") { on += 1; }
    }
    n > 0 && on == n
}

/// v334 ROOT-133a: 取 <location ref="G4:K7"/> 的范围,返回 (r1,c1,r2,c2),均 0-indexed。
/// 用于只清空透视表自己的静态快照区域,避免误伤同 sheet 的源数据。
pub fn parse_pivot_location(xml: &str) -> Option<(u32, u32, u32, u32)> {
    let pos = xml.find("<location")?;
    let tail = &xml[pos..];
    let end = tail.find('>')?;
    let tag = &tail[..end];
    let rpos = tag.find("ref=\"")? + 5;
    let rest = &tag[rpos..];
    let ref_str = &rest[..rest.find('"')?];
    let (r1, c1) = parse_cell_ref_top_left(ref_str)?;
    let (r2, c2) = parse_cell_ref_bottom_right(ref_str)?;
    Some((r1, c1, r2, c2))
}

/// v156：B路径接线专用 —— 从 pivotTable.xml 提取"透视表配置"（字段轴分类、
/// 值字段聚合方式），不构建 row_tree/col_tree（那部分依赖有bug的
/// expand_to_tree，见v153 3.3节，A路径整体禁用后不再使用）。
///
/// 复用 parse_pivot_table 里 pivotFields/rowFields/colFields/pageFields/
/// dataFields 的解析逻辑，但完全跳过 rowItems/colItems/<i>/<x> 解析——
/// 那部分是树构建专属输入，本函数不需要。
///
/// 返回值供调用方（xlsx.rs）转换为 pivot-engine::PivotConfig，本函数
/// 不直接依赖 pivot-engine（保持 roe-parser 不跨层依赖）。
pub struct PivotConfigExtract {
    pub row_fields: Vec<String>,
    pub col_fields: Vec<String>,
    /// (source_column, agg) —— source_column 优先取 PivotFieldDef 的
    /// source_field 语义（即 field_names[fld]，dataField fld 索引直接
    /// 映射的真实列名），agg 是 xlsx dataField subtotal 原始值
    /// （如 "sum"/"average"/"countNums"），调用方需按 ROOT-057/既有
    /// xlsx.rs 映射表转换为 ROE 内部聚合命名。
    pub value_fields: Vec<(String, String)>,
    /// 筛选字段名列表（不含用户已选中的具体筛选值 —— 项目当前未实现
    /// 透视表筛选功能，本函数只收集字段名，filters 由调用方传空处理）。
    pub filter_fields: Vec<String>,
    /// v337:有 h="1" 隐藏项的字段 -> 可见值列表(sharedItems 字符串形式)
    pub visible_filters: std::collections::HashMap<String, Vec<String>>,
    /// v354: 分组页字段筛选 (字段名, base 列下标, groupBy, 起始年, 允许的 groupItems 下标)
    pub grouped_page_filters: Vec<(String, usize, String, i32, Vec<usize>)>,
    /// v340 C2: 重算前需补进源数据的日期派生列(目前仅 years)
    pub derived_cols: Vec<crate::ooxml::pivot_date_group::DerivedDateCol>,
    /// v342: 折叠截断掉的列字段层数
    pub header_layers_extra: u32,
    pub group_item_labels: std::collections::HashMap<String, Vec<String>>,
    /// v342: 值字段格式码(按 dataFields 顺序)
    pub value_num_fmts: Vec<Option<String>>,
    /// v342: 行字段格式码(字段名 -> 格式码)
    pub row_field_num_fmts: std::collections::HashMap<String, String>,
    /// v342: 表头角标文案
    pub row_header_caption: Option<String>,
    pub col_header_caption: Option<String>,
    /// v356: location@firstHeaderRow(缺省 None 按 1 处理)
    pub first_header_row: Option<u32>,
    /// v356: dataCaption(值标题文案)
    pub data_caption: Option<String>,
    /// v357: grandTotalCaption(总计标题文案)
    pub grand_total_caption: Option<String>,
    /// v358: 收起且仍显示的列字段名
    pub collapsed_col_fields: Vec<String>,
    /// v360: 截断前完整列字段(无截断为空)
    pub col_fields_full: Vec<String>,
    /// v360: 全部项收起的分组字段名
    pub collapsed_fields: Vec<String>,
    /// v346: pivotCacheDefinition 的 recordCount(用于补回源区域尾部的空白记录)
    pub cache_record_count: Option<u32>,
    /// v350: 日期字段名(缓存 containsDate=1)
    pub date_fields: Vec<String>,
    /// v352: 排序声明 (字段名, 是否升序),目前只含 descending 的行/列字段
    pub sort: Vec<(String, bool)>,
}

/// v342: 读根元素的 rowHeaderCaption / colHeaderCaption(缺省 None)。
pub fn parse_pivot_header_captions(xml: &str) -> (Option<String>, Option<String>) {
    let Some(pos) = xml.find("<pivotTableDefinition") else { return (None, None) };
    let tail = &xml[pos..];
    let Some(end) = tail.find('>') else { return (None, None) };
    let tag = &tail[..end];
    let attr = |name: &str| -> Option<String> {
        let key = format!(" {}=\"", name);
        let i = tag.find(&key)? + key.len();
        let v = &tag[i..];
        let v = &v[..v.find('"')?];
        let v = v.replace("&quot;", "\"").replace("&apos;", "'").replace("&lt;", "<").replace("&gt;", ">").replace("&amp;", "&");
        if v.is_empty() { None } else { Some(v) }
    };
    (attr("rowHeaderCaption"), attr("colHeaderCaption"))
}

/// v342: 读 pivotTable.xml 的数字格式 id。返回 (pivotField 按下标的 numFmtId, dataField 按顺序的 numFmtId,缺省 0)。
pub fn parse_pivot_num_fmt_ids(xml: &str) -> (Vec<Option<u32>>, Vec<u32>) {
    fn tag_attr(tag: &str, name: &str) -> Option<String> {
        let key = format!(" {}=\"", name);
        let i = tag.find(&key)? + key.len();
        let v = &tag[i..];
        Some(v[..v.find('"')?].to_string())
    }
    let mut pf: Vec<Option<u32>> = Vec::new();
    if let Some(s) = xml.find("<pivotFields") {
        let e = xml[s..].find("</pivotFields>").map(|x| s + x).unwrap_or(xml.len());
        let sec = &xml[s..e];
        let mut pos = 0usize;
        while let Some(i) = sec[pos..].find("<pivotField") {
            let st = pos + i;
            let after = sec[st + "<pivotField".len()..].chars().next().unwrap_or('>');
            pos = st + "<pivotField".len();
            if !(after == ' ' || after == '/' || after == '>') { continue; }
            let end = sec[st..].find('>').map(|x| st + x).unwrap_or(sec.len());
            let tag = &sec[st..end];
            pf.push(tag_attr(tag, "numFmtId").and_then(|v| v.parse::<u32>().ok()));
        }
    }
    let mut df: Vec<u32> = Vec::new();
    if let Some(s) = xml.find("<dataFields") {
        let e = xml[s..].find("</dataFields>").map(|x| s + x).unwrap_or(xml.len());
        let sec = &xml[s..e];
        let mut pos = 0usize;
        while let Some(i) = sec[pos..].find("<dataField ") {
            let st = pos + i;
            pos = st + "<dataField ".len();
            let end = sec[st..].find('>').map(|x| st + x).unwrap_or(sec.len());
            let tag = &sec[st..end];
            df.push(tag_attr(tag, "numFmtId").and_then(|v| v.parse::<u32>().ok()).unwrap_or(0));
        }
    }
    (pf, df)
}

/// 从 pivotTable.xml 读取透视表名称与样式名。
/// 返回 (pivotTableDefinition@name, pivotTableStyleInfo@name),缺失为 None。
pub fn parse_pivot_table_info(xml: &str) -> (Option<String>, Option<String>) {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);
    let mut table_name: Option<String> = None;
    let mut style_name: Option<String> = None;
    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) | Ok(Event::Empty(e)) => {
                let tag = e.name().as_ref().to_vec();
                let is_def = tag.as_slice() == b"pivotTableDefinition";
                let is_style = tag.as_slice() == b"pivotTableStyleInfo";
                if is_def || is_style {
                    let val = e.attributes()
                        .filter_map(|a| a.ok())
                        .find(|a| a.key.as_ref() == b"name")
                        .map(|a| a.unescape_value()
                            .map(|c| c.into_owned())
                            .unwrap_or_else(|_| String::from_utf8_lossy(&a.value).into_owned()));
                    if is_def { table_name = val; } else { style_name = val; }
                }
            }
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
    }
    (table_name, style_name)
}

/// v352: 返回 sortType="descending" 的 pivotField 下标(按 pivotField 出现顺序)。
pub fn parse_pivot_sort_desc_indices(xml: &str) -> Vec<usize> {
    let mut out: Vec<usize> = Vec::new();
    let mut idx = 0usize;
    let mut rest = xml;
    while let Some(i) = rest.find("<pivotField ") {
        let tail = &rest[i..];
        let end = tail.find('>').unwrap_or(tail.len());
        let tag = &tail[..end];
        // 带 autoSortScope 的是"按值排序"(依据某个值字段),不是按标签,这里不处理
        let self_closed = tag.ends_with('/');
        let has_auto = !self_closed && {
            let body_end = tail.find("</pivotField>").unwrap_or(tail.len());
            tail[..body_end].contains("<autoSortScope")
        };
        if tag.contains("sortType=\"descending\"") && !has_auto {
            out.push(idx);
        }
        idx += 1;
        rest = &tail[end..];
    }
    out
}

pub fn extract_pivot_config(xml: &str, field_names: &[String]) -> Option<PivotConfigExtract> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);

    let mut row_field_indices: Vec<usize> = Vec::new();
    let mut col_field_indices: Vec<usize> = Vec::new();
    let mut page_field_indices: Vec<usize> = Vec::new();
    let mut data_field_names: Vec<(usize, String, String)> = Vec::new(); // (fld index, name, subtotal)

    let mut in_row_fields = false;
    let mut in_col_fields = false;
    let mut in_page_fields = false;
    let mut in_data_fields = false;

    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) | Ok(Event::Empty(e)) => {
                let name = e.name().as_ref().to_vec();
                let attrs: Vec<_> = e.attributes().filter_map(|a| a.ok()).collect();
                let get = |k: &[u8]| -> String {
                    attrs.iter().find(|a| a.key.as_ref() == k)
                        .map(|a| String::from_utf8_lossy(&a.value).into_owned())
                        .unwrap_or_default()
                };

                match name.as_slice() {
                    b"rowFields" => { in_row_fields = true; }
                    b"colFields" => { in_col_fields = true; }
                    b"pageFields" => { in_page_fields = true; }
                    b"field" if in_row_fields => {
                        let x: i32 = get(b"x").parse().unwrap_or(-1);
                        if x >= 0 { row_field_indices.push(x as usize); }
                    }
                    b"field" if in_col_fields => {
                        let x: i32 = get(b"x").parse().unwrap_or(-1);
                        if x >= 0 { col_field_indices.push(x as usize); }
                    }
                    b"pageField" if in_page_fields => {
                        let fld: i32 = get(b"fld").parse().unwrap_or(-1);
                        if fld >= 0 { page_field_indices.push(fld as usize); }
                    }
                    b"dataFields" => { in_data_fields = true; }
                    b"dataField" if in_data_fields => {
                        let name_str = get(b"name");
                        let fld: usize = get(b"fld").parse().unwrap_or(0);
                        let subtotal = get(b"subtotal");
                        let subtotal = if subtotal.is_empty() { "sum".to_string() } else { subtotal };
                        data_field_names.push((fld, name_str, subtotal));
                    }
                    _ => {}
                }
            }
            Ok(Event::End(e)) => {
                match e.name().as_ref() {
                    b"rowFields" => { in_row_fields = false; }
                    b"colFields" => { in_col_fields = false; }
                    b"pageFields" => { in_page_fields = false; }
                    b"dataFields" => { in_data_fields = false; }
                    _ => {}
                }
            }
            Ok(Event::Eof) => break,
            Err(_) => break,
            _ => {}
        }
    }

    let row_fields: Vec<String> = row_field_indices.iter()
        .map(|&i| field_names.get(i).cloned().unwrap_or_else(|| format!("field_{i}")))
        .collect();
    let col_fields: Vec<String> = col_field_indices.iter()
        .map(|&i| field_names.get(i).cloned().unwrap_or_else(|| format!("field_{i}")))
        .collect();
    let filter_fields: Vec<String> = page_field_indices.iter()
        .map(|&i| field_names.get(i).cloned().unwrap_or_else(|| format!("field_{i}")))
        .collect();
    let value_fields: Vec<(String, String)> = data_field_names.iter()
        .map(|(fld, _name, subtotal)| {
            let source_column = field_names.get(*fld).cloned().unwrap_or_else(|| format!("field_{fld}"));
            (source_column, subtotal.clone())
        })
        .collect();

    if row_fields.is_empty() && col_fields.is_empty() && value_fields.is_empty() {
        return None;
    }

    // v352: pivotField sortType="descending" -> (字段名, false);仅行/列字段生效
    let sort: Vec<(String, bool)> = parse_pivot_sort_desc_indices(xml)
        .into_iter()
        .filter_map(|i| field_names.get(i).cloned())
        .filter(|n| row_fields.contains(n) || col_fields.contains(n))
        .map(|n| (n, false))
        .collect();
    Some(PivotConfigExtract { row_fields, col_fields, value_fields, filter_fields, visible_filters: Default::default(), grouped_page_filters: Vec::new(), derived_cols: Vec::new(), header_layers_extra: 0, value_num_fmts: Vec::new(), row_field_num_fmts: Default::default(), row_header_caption: None, col_header_caption: None, data_caption: None, grand_total_caption: None, collapsed_col_fields: Vec::new(), col_fields_full: Vec::new(), collapsed_fields: Vec::new(), first_header_row: None, cache_record_count: None, date_fields: Vec::new(), group_item_labels: Default::default(), sort })
}

/// 由 (compact, outline) 属性判定布局;字段级优先于根属性;未显式声明返回 None(保持默认 Outline)。
fn layout_from_attrs(
    fld: Option<(String, String)>,
    root: &(String, String),
) -> Option<roe_model::calc::PivotLayoutMode> {
    use roe_model::calc::PivotLayoutMode as M;
    let (lc, mut lo) = fld.unwrap_or_else(|| root.clone());
    // v336 ROOT-142f: 字段写了 compact 却没写 outline 时,outline 继承根标签
    // (写出器的 Tabular 根标签无 outline,Excel 大纲样本根标签 outline="1",两者字段级写法相同)
    if !lc.is_empty() && lo.is_empty() {
        lo = root.1.clone();
    }
    if lc == "0" {
        Some(if lo == "1" { M::Outline } else { M::Tabular })
    } else if lc == "1" || (lc.is_empty() && lo == "1") {
        Some(M::Compact)
    } else {
        None
    }
}

/// 仅解析 pivotTableDefinition 的布局形态(导入重建时使用)。
pub fn parse_pivot_layout(xml: &str) -> Option<roe_model::calc::PivotLayoutMode> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);
    let mut root: (String, String) = (String::new(), String::new());
    let mut fld: Option<(String, String)> = None;
    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) | Ok(Event::Empty(e)) => {
                let attrs: Vec<_> = e.attributes().filter_map(|a| a.ok()).collect();
                let get = |k: &[u8]| -> String {
                    attrs.iter().find(|a| a.key.as_ref() == k)
                        .map(|a| String::from_utf8_lossy(&a.value).into_owned())
                        .unwrap_or_default()
                };
                match e.name().as_ref() {
                    b"pivotTableDefinition" => { root = (get(b"compact"), get(b"outline")); }
                    b"pivotField" if fld.is_none() && !get(b"axis").is_empty() => {
                        let fl = (get(b"compact"), get(b"outline"));
                        if !(fl.0.is_empty() && fl.1.is_empty()) { fld = Some(fl); }
                    }
                    _ => {}
                }
            }
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
    }
    layout_from_attrs(fld, &root)
}

/// 仅解析小计位置:第一个轴字段的 subtotalTop="0" 即小计在组底(默认/缺省为在上)。
/// 只对大纲/紧凑有意义;表格形式恒在组末,读到的值不影响渲染。
pub fn parse_pivot_subtotals_bottom(xml: &str) -> bool {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);
    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) | Ok(Event::Empty(e)) => {
                if e.name().as_ref() == b"pivotField" {
                    let attrs: Vec<_> = e.attributes().filter_map(|a| a.ok()).collect();
                    let get = |k: &[u8]| -> String {
                        attrs.iter().find(|a| a.key.as_ref() == k)
                            .map(|a| String::from_utf8_lossy(&a.value).into_owned())
                            .unwrap_or_default()
                    };
                    if !get(b"axis").is_empty() {
                        return get(b"subtotalTop") == "0";
                    }
                }
            }
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
    }
    false
}

pub fn parse_pivot_table(xml: &str, field_names: &[String], cache_fields: &[Vec<String>]) -> Option<PivotMeta> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);

    // 字段名列表（从 cacheDefinition 的 cacheField name 属性读，这里用索引对应）
    // 我们从 pivotFields 读 axis 来分类，从 dataFields 读 name
    let mut pivot_field_axes: Vec<String> = Vec::new(); // "page"/"row"/"col"/"data"/""
    let mut data_field_names: Vec<(usize, String, String)> = Vec::new(); // (fld index, name, subtotal)
    let mut row_field_indices: Vec<usize> = Vec::new();
    let mut col_field_indices: Vec<usize> = Vec::new();
    let mut page_field_indices: Vec<usize> = Vec::new();

    // rowItems / colItems
    let mut row_items: Vec<CompressedItem> = Vec::new();
    let mut col_items: Vec<CompressedItem> = Vec::new();

    // 解析上下文
    let mut in_pivot_fields = false;
    let mut in_row_fields = false;
    let mut in_col_fields = false;
    let mut in_row_items = false;
    let mut in_col_items = false;
    let mut in_data_fields = false;
    let mut in_page_fields = false;

    // 当前 <i> 解析状态
    let mut cur_item: Option<CompressedItem> = None;
    // pivotFields 里当前字段的 items 顺序表（索引→sharedItems索引）
    let mut cur_field_item_order: Vec<usize> = Vec::new();
    // 各字段的 items 顺序表
    let mut field_item_orders: Vec<Vec<usize>> = Vec::new();
    let mut in_pivot_field_items = false;
    let mut cur_axis = String::new();
    let mut base_row: u32 = 0;
    let mut base_col: u32 = 0;
    let mut last_row: u32 = 0;
    let mut last_col: u32 = 0;
    let mut row_grand_totals: bool = true;
    let mut col_grand_totals: bool = true;
    // ROOT-060: 值字段展开方向，默认false（展开在列方向，即当前已支持的场景）
    let mut data_on_rows: bool = false;
    // 布局:根属性 (compact, outline) 与第一个轴字段的 (compact, outline),字段级优先
    let mut root_layout: (String, String) = (String::new(), String::new());
    let mut fld_layout: Option<(String, String)> = None;

    loop {
        let evt = reader.read_event();
        // ROOT-064: <pivotField .../> 自闭合标签（如 case6 的 C 字段 dataField="1"，
        // 没有 <items> 子元素）不会触发 Event::End，导致该字段永远不会被 push 进
        // field_item_orders，使后续字段的下标整体错位一位（本应是 field_item_orders[3]
        // 的 D 字段顺序表被错误存到了 field_item_orders[2]，导致 resolve_items 查询
        // D 字段时用 field_idx=3 查出界外/错位的内容，case6 三层嵌套场景数值错位的根因）。
        // 修复：显式判断这次事件是否为 Empty，若是且当前标签是 pivotField，在处理完
        // Start 语义后立即补做 End 语义本该做的 push，不依赖不会到来的 End 事件。
        let is_empty_event = matches!(evt, Ok(Event::Empty(_)));
        match evt {
            Ok(Event::Start(e)) | Ok(Event::Empty(e)) => {
                let name = e.name().as_ref().to_vec();
                let attrs: Vec<_> = e.attributes().filter_map(|a| a.ok()).collect();
                let get = |k: &[u8]| -> String {
                    attrs.iter().find(|a| a.key.as_ref() == k)
                        .map(|a| String::from_utf8_lossy(&a.value).into_owned())
                        .unwrap_or_default()
                };

                match name.as_slice() {
                    b"pivotTableDefinition" => {
                        let rgt = get(b"rowGrandTotals");
                        let cgt = get(b"colGrandTotals");
                        if rgt == "0" { row_grand_totals = false; }
                        if cgt == "0" { col_grand_totals = false; }
                        root_layout = (get(b"compact"), get(b"outline"));
                        // ROOT-060: dataOnRows属性标记值字段(dataFields)展开方向。
                        // "1"=展开在行方向（此时rowFields里会有field x="-2"占位，
                        // 真实分组字段都在colFields）；缺省或"0"=展开在列方向（默认，
                        // 已有col_header_rows/渲染逻辑按此假设实现）。
                        let dor = get(b"dataOnRows");
                        if dor == "1" { data_on_rows = true; }
                    }
                    b"location" => {
                        let ref_str = get(b"ref");
                        if let Some((r, c)) = parse_cell_ref_top_left(&ref_str) {
                            base_row = r;
                            base_col = c;
                        }
                        if let Some((r, c)) = parse_cell_ref_bottom_right(&ref_str) {
                            last_row = r;
                            last_col = c;
                        }
                    }
                    b"pivotFields" => { in_pivot_fields = true; }
                    b"pivotField" if in_pivot_fields => {
                        cur_axis = get(b"axis");
                        if !cur_axis.is_empty() && fld_layout.is_none() {
                            let fl = (get(b"compact"), get(b"outline"));
                            if !(fl.0.is_empty() && fl.1.is_empty()) { fld_layout = Some(fl); }
                        }
                        cur_field_item_order = Vec::new();
                        if is_empty_event {
                            // 自闭合 <pivotField .../>：不会有 End 事件，立即补做
                            // push，避免 field_item_orders 少一个元素导致后续
                            // 字段下标整体错位（ROOT-064）。
                            pivot_field_axes.push(cur_axis.clone());
                            field_item_orders.push(cur_field_item_order.clone());
                            cur_axis.clear();
                        }
                    }
                    b"items" if in_pivot_fields => { in_pivot_field_items = true; }
                    b"item" if in_pivot_field_items => {
                        let t = get(b"t");
                        if t.is_empty() {
                            let x: usize = get(b"x").parse().unwrap_or(0);
                            cur_field_item_order.push(x);
                        }
                        // t="default" 是小计占位，跳过
                    }
                    b"rowFields" => { in_row_fields = true; }
                    b"colFields" => { in_col_fields = true; }
                    b"pageFields" => { in_page_fields = true; }
                    b"field" if in_row_fields => {
                        let x: i32 = get(b"x").parse().unwrap_or(-1);
                        if x >= 0 { row_field_indices.push(x as usize); }
                    }
                    b"field" if in_col_fields => {
                        let x: i32 = get(b"x").parse().unwrap_or(-1);
                        if x >= 0 { col_field_indices.push(x as usize); }
                        // x=-2 是数据字段层，忽略（已通过 dataFields 处理）
                    }
                    b"pageField" if in_page_fields => {
                        let fld: i32 = get(b"fld").parse().unwrap_or(-1);
                        if fld >= 0 { page_field_indices.push(fld as usize); }
                    }
                    b"rowItems" => { in_row_items = true; }
                    b"colItems" => { in_col_items = true; }
                    b"i" if in_row_items || in_col_items => {
                        let r: usize = get(b"r").parse().unwrap_or(0);
                        let t = get(b"t");
                        let is_subtotal = t == "default" || t == "grand";
                        cur_item = Some(CompressedItem { r, values: Vec::new(), is_subtotal });
                    }
                    b"x" if cur_item.is_some() => {
                        // ROOT-062(子问题2) + ROOT-063: <x/> 空标签（无 v 属性）在 OOXML 规范里
                        // 分两种语义，必须按 <i> 是否为 subtotal/grand 行区分处理：
                        //   1) 普通数据行（is_subtotal=false）：空 <x/> 按规范默认值 v="0" 处理，
                        //      这是官方允许的省略写法（如 case5 的 <i><x/></i> 表示 A 字段第0项），
                        //      必须 push 索引 "0"，否则会丢失该字段的合法索引，导致
                        //      row_tree/col_tree 少掉整条路径（ROOT-063 case5/6/14 回归的根因）。
                        //   2) subtotal/grand 行（is_subtotal=true，如 t="grand" 的 <i t="grand">
                        //      <x/></i>）：空 <x/> 是纯占位，没有实际索引语义，此前
                        //      get(b"v").parse().unwrap_or(0) 会把它错误退化成索引 "0" 并 push，
                        //      导致 expand_to_tree 把这条纯占位记录当成一条完整数据路径插入，
                        //      凭空多出幽灵节点（ROOT-062 子问题2 case10 的根因）。这种情况必须
                        //      跳过，不 push。
                        let has_v = attrs.iter().any(|a| a.key.as_ref() == b"v");
                        let is_subtotal_row = cur_item.as_ref().map(|it| it.is_subtotal).unwrap_or(false);
                        if has_v {
                            let v: usize = get(b"v").parse().unwrap_or(0);
                            if let Some(ref mut item) = cur_item {
                                item.values.push(v.to_string()); // 暂存索引字符串，后面转换
                            }
                        } else if !is_subtotal_row {
                            // 普通行的空 <x/>，按规范默认索引 0 处理
                            if let Some(ref mut item) = cur_item {
                                item.values.push("0".to_string());
                            }
                        }
                        // else: subtotal/grand 行的空 <x/>，纯占位，跳过不 push
                    }
                    b"dataFields" => { in_data_fields = true; }
                    b"dataField" if in_data_fields => {
                        let name_str = get(b"name");
                        let fld: usize = get(b"fld").parse().unwrap_or(0);
                        let subtotal = get(b"subtotal");
                        let subtotal = if subtotal.is_empty() { "sum".to_string() } else { subtotal };
                        data_field_names.push((fld, name_str, subtotal));
                    }
                    _ => {}
                }
            }
            Ok(Event::End(e)) => {
                match e.name().as_ref() {
                    b"pivotFields" => { in_pivot_fields = false; }
                    b"pivotField" if in_pivot_fields => {
                        pivot_field_axes.push(cur_axis.clone());
                        field_item_orders.push(cur_field_item_order.clone());
                        cur_axis.clear();
                    }
                    b"items" if in_pivot_fields => { in_pivot_field_items = false; }
                    b"rowFields" => { in_row_fields = false; }
                    b"colFields" => { in_col_fields = false; }
                    b"pageFields" => { in_page_fields = false; }
                    b"rowItems" => { in_row_items = false; }
                    b"colItems" => { in_col_items = false; }
                    b"dataFields" => { in_data_fields = false; }
                    b"i" if !in_pivot_fields => {
                        if let Some(item) = cur_item.take() {
                            if in_row_items { row_items.push(item); }
                            else if in_col_items { col_items.push(item); }
                        }
                    }
                    _ => {}
                }
            }
            Ok(Event::Eof) => break,
            Err(_) => break,
            _ => {}
        }
    }

    // 把 items 里的索引字符串转换成实际值字符串
    // row/col items 的 values 是 sharedItems 的索引，但要先通过 field_item_orders 间接查
    // field_item_orders[field_idx][order_pos] = sharedItems_idx
    // rowItems 各层对应的字段索引 = row_field_indices[layer]
    let resolve_items = |items: &mut Vec<CompressedItem>, field_indices: &[usize]| {
        let depth = field_indices.len();
        for item in items.iter_mut() {
            for (layer_offset, v_str) in item.values.iter_mut().enumerate() {
                let layer = item.r + layer_offset;
                if layer >= depth { break; }
                let field_idx = field_indices[layer];
                let order_idx: usize = v_str.parse().unwrap_or(0);
                // 通过 field_item_orders 找到 sharedItems 索引
                let shared_idx = field_item_orders.get(field_idx)
                    .and_then(|ord| ord.get(order_idx))
                    .copied()
                    .unwrap_or(order_idx);
                // 从 cache_fields 取实际字符串
                *v_str = cache_fields.get(field_idx)
                    .and_then(|f| f.get(shared_idx))
                    .cloned()
                    .unwrap_or_else(|| format!("[{shared_idx}]"));
            }
        }
    };

    let mut row_items_resolved = row_items;
    let mut col_items_resolved = col_items;
    resolve_items(&mut row_items_resolved, &row_field_indices);
    resolve_items(&mut col_items_resolved, &col_field_indices);

    // 构建树
    let row_tree = expand_to_tree(&row_items_resolved, row_field_indices.len());
    let col_tree = expand_to_tree(&col_items_resolved, col_field_indices.len());

    // 字段名
    let row_field_names: Vec<String> = row_field_indices.iter()
        .map(|&i| field_names.get(i).cloned().unwrap_or_else(|| format!("field_{i}")))
        .collect();
    let col_field_names: Vec<String> = col_field_indices.iter()
        .map(|&i| field_names.get(i).cloned().unwrap_or_else(|| format!("field_{i}")))
        .collect();
    let filter_fields: Vec<PivotFieldDef> = page_field_indices.iter()
        .map(|&i| PivotFieldDef::new(field_names.get(i).cloned().unwrap_or_else(|| format!("field_{i}"))))
        .collect();
    let value_fields: Vec<PivotFieldDef> = data_field_names.iter()
        .map(|(fld, name, subtotal)| {
            let mut def = PivotFieldDef::new(name.clone());
            def.agg = Some(subtotal.clone());
            // ROOT-057: fld 是原始 pivotFields 索引，对应真实数据源列名。
            // 不能从 name（展示标签，如 "Sum of C"/"求和项:C"）反推列名，
            // 格式因 Excel 语言环境而异，字符串解析不可靠。
            def.source_field = field_names.get(*fld).cloned();
            def
        })
        .collect();

    // v339: 只有 1 个值字段时 dataOnRows="1" 没有意义(LibreOffice 等生成的文件常带此属性;
    // 写出端 xlsx_pivot_writer 也只在多值字段时才写)。不忽略的话会在数据区第一行多排一行值字段名。
    let data_on_rows = data_on_rows && value_fields.len() > 1;

    let filter_row_count = filter_fields.len() as u32;
    // ROOT-061: "值"标题行只在存在 col_field_names 时才需要（多值字段横向展开在列头里）。
    // 无 col_fields、仅 value_fields.len()>1 的场景（如 1row2col，无列字段）不应多出这一行，
    // 表头应直接是 "Row Labels | Sum of B | Sum of C" 一行。
    let col_header_rows = col_field_names.len() as u32
        + if value_fields.len() > 1 && !col_field_names.is_empty() { 1 } else { 0 };
    // ROOT-060: dataOnRows=true 时，"值/Values"标题行紧跟数据行（Sum of C/Sum of D），
    // 中间不需要额外空行（"+1空行"是为dataOnCols场景设计，dataOnRows场景会导致多余空行）。
    let data_row_start = if data_on_rows {
        filter_row_count + col_header_rows
    } else {
        filter_row_count + 1 + col_header_rows // +1 空行
    };
    let data_col_start = (row_field_names.len() as u32).max(1); // 至少留1列给角落标题格

    let mut meta = PivotMeta {
        source_sheet: String::new(), // xlsx.rs 调用时填入
        agg: "sum".into(),
        filter_fields,
        row_field_names,
        col_field_names,
        value_fields,
        base_row,
        base_col,
        last_row,
        last_col,
        col_tree,
        row_tree,
        data_row_start,
        data_col_start,
        row_grand_totals,
        col_grand_totals,
        data_on_rows,
        ..Default::default()
    };
    if let Some(m) = layout_from_attrs(fld_layout.clone(), &root_layout) {
        if matches!(m, roe_model::calc::PivotLayoutMode::Compact) { meta.data_col_start = 1; }
        meta.layout_mode = m;
    }
    meta.compute_spans();
    Some(meta)
}

/// v339: 缓存 sharedItems 里的日期项是 ISO 文本(2016-01-06T00:00:00),而重算路径的行键是
/// Excel 序列号文本(42375,日期列以 f64 进 DataFrame)。白名单要与路径键同口径,故在此转换。
/// 只转换形如 YYYY-MM-DDTHH:MM:SS 的值,其余原样返回;整数天去掉 ".0",带时间保留小数。
/// 仅用于白名单,不改共用的 cache_fields,避免影响静态快照路径的标签。
fn iso_date_to_serial_text(v: &str) -> String {
    let b = v.as_bytes();
    if b.len() < 19 || b[4] != b'-' || b[7] != b'-' || b[10] != b'T' || b[13] != b':' || b[16] != b':' {
        return v.to_string();
    }
    let num = |a: usize, z: usize| v.get(a..z).and_then(|x| x.parse::<i64>().ok());
    let (Some(y), Some(m), Some(d), Some(hh), Some(mi), Some(ss)) =
        (num(0, 4), num(5, 7), num(8, 10), num(11, 13), num(14, 16), num(17, 19)) else { return v.to_string() };
    // civil -> 1970 起天数(Howard Hinnant 算法),再 +25569 得 1900 系统序列号
    let (yy, mm) = if m <= 2 { (y - 1, m + 9) } else { (y, m - 3) };
    let era = yy.div_euclid(400);
    let yoe = yy - era * 400;
    let doy = (153 * mm + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146097 + doe - 719468 + 25569;
    let secs = hh * 3600 + mi * 60 + ss;
    if secs == 0 {
        format!("{}", days)
    } else {
        format!("{}", days as f64 + secs as f64 / 86400.0)
    }
}

/// v339 C1: 返回缓存定义里带 <groupItems> 的字段名(日期/数值分组字段)。
/// 这类字段在 pivotField/items 里的 x 指向 groupItems 下标而不是 sharedItems 下标,
/// 分组(C2)未实现前,不能按 sharedItems 套用 h="1" 隐藏项。
pub fn parse_cache_grouped_field_names(xml: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);
    let mut cur_name: Option<String> = None;
    let mut grouped = false;
    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) => {
                match e.name().as_ref() {
                    b"cacheField" => {
                        cur_name = Some(e.attributes()
                            .filter_map(|a| a.ok())
                            .find(|a| a.key.as_ref() == b"name")
                            .map(|a| String::from_utf8_lossy(&a.value).into_owned())
                            .unwrap_or_default());
                        grouped = false;
                    }
                    b"groupItems" if cur_name.is_some() => { grouped = true; }
                    _ => {}
                }
            }
            Ok(Event::End(e)) => {
                if e.name().as_ref() == b"cacheField" {
                    if grouped {
                        if let Some(n) = cur_name.take() { out.push(n); }
                    }
                    cur_name = None;
                    grouped = false;
                }
            }
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
    }
    out
}

/// v337 任务A:读取 pivotField/items 里带 h="1" 的隐藏项,返回 字段名 -> 可见值列表。
/// 只收录至少有一个隐藏项的字段;t="default" 小计占位不算数据项。
/// 值取自 cache_fields(sharedItems 字符串,<m/> 为空串)。
pub fn extract_pivot_visible_filters(
    xml: &str,
    field_names: &[String],
    cache_fields: &[Vec<String>],
) -> std::collections::HashMap<String, Vec<String>> {
    let mut out: std::collections::HashMap<String, Vec<String>> = std::collections::HashMap::new();
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);

    let mut in_pivot_fields = false;
    let mut field_idx: usize = 0;
    let mut in_field_items = false;
    let mut visible: Vec<String> = Vec::new();
    let mut any_hidden = false;

    // 自闭合 <pivotField/> 没有 End 事件,需立即收尾
    let finish = |idx: usize, visible: &mut Vec<String>, any_hidden: &mut bool,
                  out: &mut std::collections::HashMap<String, Vec<String>>| {
        if *any_hidden {
            if let Some(name) = field_names.get(idx) {
                out.insert(name.clone(), std::mem::take(visible));
            }
        }
        visible.clear();
        *any_hidden = false;
    };

    loop {
        let ev = reader.read_event();
        let is_empty_ev = matches!(ev, Ok(Event::Empty(_)));
        match ev {
            Ok(Event::Start(e)) | Ok(Event::Empty(e)) => {
                let name = e.name().as_ref().to_vec();
                let attrs: Vec<_> = e.attributes().filter_map(|a| a.ok()).collect();
                let get = |k: &[u8]| -> String {
                    attrs.iter().find(|a| a.key.as_ref() == k)
                        .map(|a| String::from_utf8_lossy(&a.value).into_owned())
                        .unwrap_or_default()
                };
                match name.as_slice() {
                    b"pivotFields" => { in_pivot_fields = true; field_idx = 0; }
                    b"pivotField" if in_pivot_fields => {
                        visible.clear();
                        any_hidden = false;
                        if is_empty_ev {
                            // 自闭合 <pivotField/> 没有 End 事件,立即收尾(ROOT-064 同类)
                            field_idx += 1;
                        }
                    }
                    b"items" if in_pivot_fields => { in_field_items = true; }
                    b"item" if in_field_items => {
                        if get(b"t").is_empty() {
                            if let Ok(x) = get(b"x").parse::<usize>() {
                                if get(b"h") == "1" {
                                    any_hidden = true;
                                } else if let Some(v) = cache_fields.get(field_idx).and_then(|c| c.get(x)) {
                                    visible.push(iso_date_to_serial_text(v));
                                }
                            }
                        }
                    }
                    _ => {}
                }
            }
            Ok(Event::End(e)) => {
                match e.name().as_ref() {
                    b"items" => { in_field_items = false; }
                    b"pivotField" if in_pivot_fields => {
                        finish(field_idx, &mut visible, &mut any_hidden, &mut out);
                        field_idx += 1;
                    }
                    b"pivotFields" => { in_pivot_fields = false; }
                    _ => {}
                }
            }
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn v337_hidden_items_visible_filters() {
        let xml = r#"<?xml version="1.0"?>
<pivotTableDefinition xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main">
<pivotFields count="4">
<pivotField axis="axisRow" showAll="0"><items count="4"><item x="2"/><item x="1"/><item h="1" x="0"/><item t="default"/></items></pivotField>
<pivotField dataField="1" showAll="0"/>
<pivotField axis="axisPage" showAll="0"><items count="3"><item h="1" x="1"/><item x="0"/><item t="default"/></items></pivotField>
<pivotField axis="axisRow" showAll="0"><items count="3"><item x="0"/><item x="1"/><item t="default"/></items></pivotField>
</pivotFields>
</pivotTableDefinition>"#;
        let names: Vec<String> = ["company", "amount", "flag", "region"].iter().map(|s| s.to_string()).collect();
        let cache: Vec<Vec<String>> = vec![
            vec!["".into(), "First".into(), "Second".into()],
            vec![],
            vec!["1".into(), "0".into()],
            vec!["N".into(), "S".into()],
        ];
        let m = extract_pivot_visible_filters(xml, &names, &cache);
        assert_eq!(m.get("company"), Some(&vec!["Second".to_string(), "First".to_string()]));
        assert_eq!(m.get("flag"), Some(&vec!["1".to_string()]));
        assert!(!m.contains_key("region"), "没有隐藏项的字段不应出现");
        assert_eq!(m.len(), 2);
    }

    #[test]
    fn test_parse_cache_definition() {
        let xml = r#"<?xml version="1.0"?>
<pivotCacheDefinition xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main">
<cacheFields count="3">
<cacheField name="Color"><sharedItems count="3"><s v="红"/><s v="蓝"/><s v="绿"/></sharedItems></cacheField>
<cacheField name="Size"><sharedItems count="2"><s v="大"/><s v="小"/></sharedItems></cacheField>
<cacheField name="Sales"><sharedItems containsNumber="1"></sharedItems></cacheField>
</cacheFields>
</pivotCacheDefinition>"#;
        let fields = parse_cache_definition(xml);
        assert_eq!(fields.1[0], vec!["红", "蓝", "绿"]);
        assert_eq!(fields.1[1], vec!["大", "小"]);
        assert_eq!(fields.1[2], Vec::<String>::new());
    }
}

// v154：integration_tests 专测A路径（open_xlsx_bytes触发的静态快照解析），
// A路径已禁用（见 xlsx.rs 对应注释），此模块暂时禁用避免测试失败。
// 原代码见 roe-parser/src/ooxml/pivot.rs.bak_before_disable_pathA_v154
/*
#[cfg(test)]
mod integration_tests {
    fn dump_pivot(label: &str, path: &str) {
        println!("\n========== {} ==========", label);
        let bytes = match std::fs::read(path) {
            Ok(b) => b,
            Err(_) => { eprintln!("skip: {} not found", path); return; }
        };
        let doc = crate::RoeDocument::open_xlsx_bytes(&bytes).expect("parse xlsx");
        let wb = match doc { crate::RoeDocument::Calc(wb) => wb, _ => panic!("not calc") };
        let pivot_sheet = match wb.sheets.iter().find(|s| s.pivot.is_some()) {
            Some(s) => s,
            None => { println!("!! no pivot sheet found in {}", path); return; }
        };
        let pivot = pivot_sheet.pivot.as_ref().unwrap();
        println!("filter_fields: {:?}", pivot.filter_fields.iter().map(|f| &f.name).collect::<Vec<_>>());
        println!("row_fields: {:?}", pivot.row_field_names);
        println!("col_fields: {:?}", pivot.col_field_names);
        println!("value_fields: {:?}", pivot.value_fields.iter().map(|f| &f.name).collect::<Vec<_>>());
        println!("data_row_start={} data_col_start={} base_row={} base_col={} data_on_rows={}", pivot.data_row_start, pivot.data_col_start, pivot.base_row, pivot.base_col, pivot.data_on_rows);
        fn dump_node(n: &roe_model::calc::PivotHeaderNode, depth: usize, path: &mut Vec<String>) {
            path.push(n.value.clone());
            println!("{}[{}] path={:?} span={} outline_span={} sub={} ch={}",
                "  ".repeat(depth + 1), n.value, path, n.cached_span, n.outline_span, n.is_subtotal, n.children.len());
            for c in &n.children {
                dump_node(c, depth + 1, path);
            }
            path.pop();
        }
        println!("col_tree children={}", pivot.col_tree.children.len());
        for c in &pivot.col_tree.children {
            let mut path = Vec::new();
            dump_node(c, 0, &mut path);
        }
        println!("row_tree children={}", pivot.row_tree.children.len());
        for r in &pivot.row_tree.children {
            let mut path = Vec::new();
            dump_node(r, 0, &mut path);
        }
    }

    #[test]
    fn test_pivot_matrix() {
        dump_pivot("1row",              "/home/yong/pivot_tests/pivot_1row.xlsx");
        dump_pivot("1col",              "/home/yong/pivot_tests/pivot_1col.xlsx");
        dump_pivot("1row1col",          "/home/yong/pivot_tests/pivot_1row1col.xlsx");
        dump_pivot("2row",              "/home/yong/pivot_tests/pivot_2row.xlsx");
        dump_pivot("2col",              "/home/yong/pivot_tests/pivot_2col.xlsx");
        dump_pivot("2row2col",          "/home/yong/pivot_tests/pivot_2row2col.xlsx");
        dump_pivot("1row1col1filter",   "/home/yong/pivot_tests/pivot_1row1col1filter.xlsx");
        dump_pivot("full_2row2col2val", "/home/yong/pivot_tests/pivot_test.xlsx");
        dump_pivot("ROOT057_case1_DataFieldInRow",
            "/home/yong/Projects/roe/test_samples/xlsx/sc_xlsx_pivot-table__PivotTableCellFormatsTest_1_DataFieldInRow_RowLabelColor.xlsx");
        dump_pivot("ROOT057_case3_DataFieldInColumn",
            "/home/yong/Projects/roe/test_samples/xlsx/sc_xlsx_pivot-table__PivotTableCellFormatsTest_3_DataFieldInColumn_ColumnLabelColor.xlsx");
        dump_pivot("ROOT060_case8_DataFieldInRow_DataColor",
            "/home/yong/Projects/roe/test_samples/xlsx/sc_xlsx_pivot-table__PivotTableCellFormatsTest_8_DataFieldInRow_DataColor.xlsx");
        dump_pivot("v124_case2_2_DataFieldInRow_ColumnLabelColor",
            "/home/yong/Projects/roe/test_samples/xlsx/sc_xlsx_pivot-table__PivotTableCellFormatsTest_2_DataFieldInRow_ColumnLabelColor.xlsx");
        dump_pivot("v124_case4_4_DataFieldInColumn_DataColor",
            "/home/yong/Projects/roe/test_samples/xlsx/sc_xlsx_pivot-table__PivotTableCellFormatsTest_4_DataFieldInColumn_DataColor.xlsx");
        dump_pivot("v124_case5_5_DataFieldInColumnAndTwoRowFields_DataColor",
            "/home/yong/Projects/roe/test_samples/xlsx/sc_xlsx_pivot-table__PivotTableCellFormatsTest_5_DataFieldInColumnAndTwoRowFields_DataColor.xlsx");
        dump_pivot("v124_case6_6_SingleDataFieldInColumn_DataColor",
            "/home/yong/Projects/roe/test_samples/xlsx/sc_xlsx_pivot-table__PivotTableCellFormatsTest_6_SingleDataFieldInColumn_DataColor.xlsx");
        dump_pivot("v124_case7_7_TwoRowTwoColumnFields_DataColor",
            "/home/yong/Projects/roe/test_samples/xlsx/sc_xlsx_pivot-table__PivotTableCellFormatsTest_7_TwoRowTwoColumnFields_DataColor.xlsx");
        dump_pivot("v124_case9_9_MultipleSelections",
            "/home/yong/Projects/roe/test_samples/xlsx/sc_xlsx_pivot-table__PivotTableCellFormatsTest_9_MultipleSelections.xlsx");
        dump_pivot("v124_case10_10_FormatDefinitionNotMatchingPivotTable",
            "/home/yong/Projects/roe/test_samples/xlsx/sc_xlsx_pivot-table__PivotTableCellFormatsTest_10_FormatDefinitionNotMatchingPivotTable.xlsx");
        dump_pivot("v124_case11_11_WholeDataColumnSelected",
            "/home/yong/Projects/roe/test_samples/xlsx/sc_xlsx_pivot-table__PivotTableCellFormatsTest_11_WholeDataColumnSelected.xlsx");
        dump_pivot("v124_case12_12_WholeLabelColumnSelected",
            "/home/yong/Projects/roe/test_samples/xlsx/sc_xlsx_pivot-table__PivotTableCellFormatsTest_12_WholeLabelColumnSelected.xlsx");
        dump_pivot("v124_case13_13_SelectionInLabelAndData",
            "/home/yong/Projects/roe/test_samples/xlsx/sc_xlsx_pivot-table__PivotTableCellFormatsTest_13_SelectionInLabelAndData.xlsx");
        dump_pivot("v124_case14_14_TwoRowsDataFieldInColumn_LabelColor",
            "/home/yong/Projects/roe/test_samples/xlsx/sc_xlsx_pivot-table__PivotTableCellFormatsTest_14_TwoRowsDataFieldInColumn_LabelColor.xlsx");
        dump_pivot("v124_case15_15_TwoDataFieldColumns_WholeDataColumnSelected",
            "/home/yong/Projects/roe/test_samples/xlsx/sc_xlsx_pivot-table__PivotTableCellFormatsTest_15_TwoDataFieldColumns_WholeDataColumnSelected.xlsx");
        // v151探针：核实小计(is_subtotal)节点是否被正确解析出来
        dump_pivot("PROBE_Pivot1_Row_Grand_Subtotals",
            "/home/yong/roe_subtotal_probe/input/sc_xlsx_pivot__Pivot1_Row_Grand_Subtotals.xlsx");
        dump_pivot("PROBE_Pivot3_Column_Grand_Subtotals",
            "/home/yong/roe_subtotal_probe/input/sc_xlsx_pivot__Pivot3_Column_Grand_Subtotals.xlsx");
    }
}
*/

#[cfg(test)]
mod pivot_info_tests {
    use super::parse_pivot_table_info;

    #[test]
    fn pivot_info_reads_name_and_style() {
        let xml = r#"<?xml version="1.0"?><pivotTableDefinition xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" name="数据透视表1" cacheId="0"><location ref="A4:E9"/><pivotTableStyleInfo name="PivotStyleLight20" showRowHeaders="1"/></pivotTableDefinition>"#;
        let (n, st) = parse_pivot_table_info(xml);
        assert_eq!(n.as_deref(), Some("数据透视表1"));
        assert_eq!(st.as_deref(), Some("PivotStyleLight20"));
    }

    #[test]
    fn pivot_info_missing_is_none() {
        let xml = r#"<pivotTableDefinition cacheId="0"><location ref="A1:B2"/></pivotTableDefinition>"#;
        let (n, st) = parse_pivot_table_info(xml);
        assert_eq!(n, None);
        assert_eq!(st, None);
    }
}

#[cfg(test)]
mod subtotal_top_tests {
    use super::parse_pivot_subtotals_bottom;

    #[test]
    fn subtotal_top_zero_means_bottom() {
        let xml = r#"<pivotTableDefinition><pivotFields count="2"><pivotField axis="axisRow" subtotalTop="0"/><pivotField dataField="1"/></pivotFields></pivotTableDefinition>"#;
        assert!(parse_pivot_subtotals_bottom(xml));
    }

    #[test]
    fn subtotal_top_default_means_top() {
        let xml = r#"<pivotTableDefinition><pivotFields count="1"><pivotField axis="axisRow"/></pivotFields></pivotTableDefinition>"#;
        assert!(!parse_pivot_subtotals_bottom(xml));
        let xml1 = r#"<pivotTableDefinition><pivotFields count="1"><pivotField axis="axisRow" subtotalTop="1"/></pivotFields></pivotTableDefinition>"#;
        assert!(!parse_pivot_subtotals_bottom(xml1));
    }

    #[test]
    fn subtotal_top_ignores_non_axis_field() {
        let xml = r#"<pivotTableDefinition><pivotFields count="2"><pivotField dataField="1" subtotalTop="0"/><pivotField axis="axisRow"/></pivotFields></pivotTableDefinition>"#;
        assert!(!parse_pivot_subtotals_bottom(xml));
    }
}

#[cfg(test)]
mod v336_subtotal_flag_tests {
    use super::parse_pivot_subtotal_flags;

    #[test]
    fn v336_subtotal_flags_all_default_subtotal_zero() {
        // 样本 7:行、列轴字段全部 defaultSubtotal="0"
        let xml = r#"<pivotFields count="5"><pivotField axis="axisRow" compact="0" showAll="0" defaultSubtotal="0"><items count="4"><item x="0"/></items></pivotField><pivotField axis="axisRow" compact="0" showAll="0" defaultSubtotal="0"><items count="2"><item x="0"/></items></pivotField><pivotField axis="axisCol" compact="0" showAll="0" defaultSubtotal="0"><items count="3"><item x="0"/></items></pivotField><pivotField dataField="1" compact="0" showAll="0" defaultSubtotal="0"/><pivotField axis="axisCol" compact="0" showAll="0" defaultSubtotal="0"><items count="4"><item x="3"/></items></pivotField></pivotFields>"#;
        assert_eq!(parse_pivot_subtotal_flags(xml), (false, false));
    }

    #[test]
    fn v336_subtotal_flags_default_on() {
        // 样本 5:带 t="default",无 defaultSubtotal 属性 => 开;无列轴字段 => 开
        let xml = r#"<pivotFields count="4"><pivotField axis="axisRow" compact="0" showAll="0"><items count="5"><item x="0"/><item t="default"/></items></pivotField><pivotField axis="axisRow" compact="0" showAll="0"><items count="3"><item x="0"/><item t="default"/></items></pivotField><pivotField dataField="1" compact="0" showAll="0"/><pivotField dataField="1" compact="0" showAll="0"/></pivotFields>"#;
        assert_eq!(parse_pivot_subtotal_flags(xml), (true, true));
        // 混合:只有部分字段关 => 仍为开
        let mixed = r#"<pivotField axis="axisRow" defaultSubtotal="0"></pivotField><pivotField axis="axisRow"></pivotField>"#;
        assert_eq!(parse_pivot_subtotal_flags(mixed), (true, true));
    }
}

#[cfg(test)]
mod v336_layout_default_tests {
    use super::parse_pivot_layout;
    use roe_model::calc::PivotLayoutMode as M;

    /// v336 ROOT-142f: pivotField 只写 compact="0"、不写 outline,根标签 outline="1" 时应判为大纲。
    #[test]
    fn v336_field_outline_defaults_true() {
        let xml = r#"<pivotTableDefinition compact="0" outline="1"><pivotFields count="1"><pivotField axis="axisRow" compact="0" showAll="0"/></pivotFields></pivotTableDefinition>"#;
        assert_eq!(parse_pivot_layout(xml), Some(M::Outline));
    }

    /// 根标签无 outline、字段只写 compact="0"(写出器的 Tabular 写法)读回表格
    #[test]
    fn v336_field_outline_inherits_root_tabular() {
        let xml = r#"<pivotTableDefinition compact="0"><pivotFields count="1"><pivotField axis="axisRow" compact="0" showAll="0"/></pivotFields></pivotTableDefinition>"#;
        assert_eq!(parse_pivot_layout(xml), Some(M::Tabular));
    }

    /// 字段显式 outline="0" 仍为表格
    #[test]
    fn v336_field_outline_explicit_zero_is_tabular() {
        let xml = r#"<pivotTableDefinition compact="0" outline="1"><pivotFields count="1"><pivotField axis="axisRow" compact="0" outline="0"/></pivotFields></pivotTableDefinition>"#;
        assert_eq!(parse_pivot_layout(xml), Some(M::Tabular));
    }
}

#[cfg(test)]
mod v336_fill_down_tests {
    use super::parse_pivot_fill_down_labels;

    /// v336 ROOT-142g: 所有行轴字段都带 fillDownLabels="1" 才算开启重复项目标签
    #[test]
    fn v336_fill_down_all_row_fields() {
        let xml = r#"<pivotFields count="3"><pivotField axis="axisRow"><extLst><ext><x14:pivotField fillDownLabels="1"/></ext></extLst></pivotField><pivotField axis="axisRow"><extLst><ext><x14:pivotField fillDownLabels="1"/></ext></extLst></pivotField><pivotField dataField="1"/></pivotFields>"#;
        assert!(parse_pivot_fill_down_labels(xml));
        let partial = r#"<pivotFields count="2"><pivotField axis="axisRow"><extLst><ext><x14:pivotField fillDownLabels="1"/></ext></extLst></pivotField><pivotField axis="axisRow"/></pivotFields>"#;
        assert!(!parse_pivot_fill_down_labels(partial));
        assert!(!parse_pivot_fill_down_labels(r#"<pivotFields count="1"><pivotField axis="axisRow"/></pivotFields>"#));
    }
}

#[cfg(test)]
mod v351_row_sub_mask_tests {
    use super::*;

    #[test]
    fn v351_row_sub_mask_outer_off_inner_default() {
        // string_field_filter 的结构:行字段 [0,2],字段 0 defaultSubtotal=0,字段 2 缺省(开)
        let xml = r#"<pivotTableDefinition><pivotFields count="3"><pivotField axis="axisRow" defaultSubtotal="0"><items count="1"><item x="0"/></items></pivotField><pivotField dataField="1"/><pivotField axis="axisRow"><items count="3"><item x="1"/><item x="0"/><item t="default"/></items></pivotField></pivotFields><rowFields count="2"><field x="0"/><field x="2"/></rowFields></pivotTableDefinition>"#;
        assert_eq!(parse_pivot_row_subtotal_off_mask(xml), 0b01, "第 0 层关,第 1 层开");
    }

    #[test]
    fn v351_row_sub_mask_follows_row_fields_order() {
        // Pivot2_Row 的结构:行字段 [1,0],字段 1 关 => 显示第 0 层关
        let xml = r#"<pivotTableDefinition><pivotFields count="3"><pivotField axis="axisRow"><items count="1"><item t="default"/></items></pivotField><pivotField axis="axisRow" defaultSubtotal="0"><items count="1"><item x="0"/></items></pivotField><pivotField dataField="1"/></pivotFields><rowFields count="2"><field x="1"/><field x="0"/></rowFields></pivotTableDefinition>"#;
        assert_eq!(parse_pivot_row_subtotal_off_mask(xml), 0b01);
    }

    #[test]
    fn v351_row_sub_mask_all_default_and_data_placeholder() {
        let xml = r#"<pivotTableDefinition><pivotFields count="2"><pivotField axis="axisRow"/><pivotField axis="axisRow" defaultSubtotal="0"/></pivotFields><rowFields count="3"><field x="0"/><field x="-2"/><field x="1"/></rowFields></pivotTableDefinition>"#;
        // x=-2 不占层:字段 1 是第 1 层
        assert_eq!(parse_pivot_row_subtotal_off_mask(xml), 0b10);
        let none = r#"<pivotTableDefinition><pivotFields count="2"><pivotField axis="axisRow"/><pivotField axis="axisRow"/></pivotFields><rowFields count="2"><field x="0"/><field x="1"/></rowFields></pivotTableDefinition>"#;
        assert_eq!(parse_pivot_row_subtotal_off_mask(none), 0);
    }
}


#[cfg(test)]
mod v352_sort_tests {
    use super::*;

    #[test]
    fn v352_sort_desc_indices() {
        let xml = r#"<pivotFields count="3"><pivotField axis="axisRow" showAll="0"/><pivotField axis="axisRow" sortType="descending" showAll="0"/><pivotField sortType="ascending"/></pivotFields>"#;
        assert_eq!(parse_pivot_sort_desc_indices(xml), vec![1]);
        assert!(parse_pivot_sort_desc_indices("<x/>").is_empty());
    }

    #[test]
    fn v352_sort_skips_value_sort() {
        let xml = r#"<pivotFields count="2"><pivotField axis="axisRow" sortType="descending"><items count="1"><item t="default"/></items><autoSortScope><pivotArea/></autoSortScope></pivotField><pivotField axis="axisRow" sortType="descending"><items count="1"><item t="default"/></items></pivotField></pivotFields>"#;
        assert_eq!(parse_pivot_sort_desc_indices(xml), vec![1]);
    }

    #[test]
    fn v352_extract_config_sort_list() {
        let xml = r#"<pivotTableDefinition><pivotFields count="2"><pivotField axis="axisRow" showAll="0"/><pivotField axis="axisRow" sortType="descending" showAll="0"/></pivotFields><rowFields count="2"><field x="0"/><field x="1"/></rowFields></pivotTableDefinition>"#;
        let names = vec!["A".to_string(), "B".to_string()];
        let cfg = extract_pivot_config(xml, &names).unwrap();
        assert_eq!(cfg.sort, vec![("B".to_string(), false)]);
    }
}
