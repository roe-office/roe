//! xlsx 透视表部件写出(纯函数,不依赖 Workbook)。
//!
//! 方案 A:不写 pivotCacheRecords;cacheDefinition 置 saveData=0 / refreshOnLoad=1,
//! pivotTable 不写 rowItems/colItems,依赖打开时刷新重算。静态 cells 由 xlsx_writer 照常写出。
//! 轴字段(行/列/筛选)限文本类,数值类轴字段与非法输入一律返回 None,调用方降级为普通表格。

pub struct PivotFieldSpec {
    pub name: String,
    /// 仅轴字段需要:去重后的取值,顺序即 sharedItems 顺序
    pub items: Vec<String>,
    /// 数值字段(值字段)置 true,写成数值型 sharedItems
    pub numeric: bool,
    /// v374:被筛掉(未选中)的取值,写成 <item h="1">;空 = 不筛选
    pub hidden: Vec<String>,
}

pub struct PivotDataSpec {
    /// 展示名,如 "Sales的Sum"
    pub name: String,
    /// 源字段在 fields 中的索引
    pub fld: usize,
    /// ROE 聚合名:sum/mean/count/min/max
    pub agg: String,
}

pub struct PivotWriteSpec {
    pub name: String,
    pub cache_id: u32,
    pub source_sheet: String,
    pub source_ref: String,
    pub fields: Vec<PivotFieldSpec>,
    pub row_fields: Vec<usize>,
    pub col_fields: Vec<usize>,
    pub page_fields: Vec<usize>,
    pub data_fields: Vec<PivotDataSpec>,
    pub data_on_rows: bool,
    /// location ref,如 "A3:E8"
    pub location_ref: String,
    pub style_name: String,
    /// xlsx 属性 rowGrandTotals / colGrandTotals 的值(调用方负责从 PivotMeta 映射)
    pub row_grand_totals: bool,
    pub col_grand_totals: bool,
    /// 布局形态(大纲/紧凑/表格),决定根属性与 pivotField 的 compact/outline 写法
    pub layout: roe_model::calc::PivotLayoutMode,
    /// 大纲/紧凑下小计在组底:pivotField 写 subtotalTop="0"(表格形式不写)
    pub subtotals_bottom: bool,
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn spec_valid(sp: &PivotWriteSpec) -> bool {
    let n = sp.fields.len();
    if n == 0 || sp.data_fields.is_empty() {
        return false;
    }
    let axis_ok = |v: &Vec<usize>| v.iter().all(|&i| i < n && !sp.fields[i].numeric);
    if !axis_ok(&sp.row_fields) || !axis_ok(&sp.col_fields) || !axis_ok(&sp.page_fields) {
        return false;
    }
    sp.data_fields.iter().all(|d| d.fld < n)
}

pub fn subtotal_attr(agg: &str) -> Option<&'static str> {
    match agg {
        "mean" => Some("average"),
        "count" => Some("count"),
        "min" => Some("min"),
        "max" => Some("max"),
        _ => None, // sum 为缺省,不写
    }
}

/// xl/pivotCache/pivotCacheDefinitionN.xml(无 records,无 r:id)
pub fn cache_definition_xml(sp: &PivotWriteSpec) -> Option<String> {
    if !spec_valid(sp) {
        return None;
    }
    let mut cf = String::new();
    for f in &sp.fields {
        let si = if f.numeric {
            r#"<sharedItems containsSemiMixedTypes="0" containsString="0" containsNumber="1"/>"#.to_string()
        } else if f.items.is_empty() {
            "<sharedItems/>".to_string()
        } else {
            let mut s = format!(r#"<sharedItems count="{}">"#, f.items.len());
            for it in &f.items {
                s.push_str(&format!(r#"<s v="{}"/>"#, esc(it)));
            }
            s.push_str("</sharedItems>");
            s
        };
        cf.push_str(&format!(r#"<cacheField name="{}" numFmtId="0">{}</cacheField>"#, esc(&f.name), si));
    }
    Some(format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<pivotCacheDefinition xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\" xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\" saveData=\"0\" refreshOnLoad=\"1\" createdVersion=\"4\" refreshedVersion=\"4\" minRefreshableVersion=\"3\"><cacheSource type=\"worksheet\"><worksheetSource ref=\"{}\" sheet=\"{}\"/></cacheSource><cacheFields count=\"{}\">{}</cacheFields><extLst><ext uri=\"{{725AE2AE-9491-48be-B2B4-4EB974FC3084}}\" xmlns:x14=\"http://schemas.microsoft.com/office/spreadsheetml/2009/9/main\"><x14:pivotCacheDefinition pivotCacheId=\"{}\"/></ext></extLst></pivotCacheDefinition>",
        esc(&sp.source_ref), esc(&sp.source_sheet), sp.fields.len(), cf, sp.cache_id
    ))
}

/// xl/pivotTables/pivotTableN.xml
pub fn pivot_table_xml(sp: &PivotWriteSpec) -> Option<String> {
    if !spec_valid(sp) {
        return None;
    }
    let n_data = sp.data_fields.len();
    let mut pf = String::new();
    for (idx, f) in sp.fields.iter().enumerate() {
        let axis = if sp.row_fields.contains(&idx) {
            Some("axisRow")
        } else if sp.col_fields.contains(&idx) {
            Some("axisCol")
        } else if sp.page_fields.contains(&idx) {
            Some("axisPage")
        } else {
            None
        };
        let is_data = sp.data_fields.iter().any(|d| d.fld == idx);
        let mut attrs = String::new();
        if let Some(a) = axis {
            attrs.push_str(&format!(r#" axis="{a}""#));
        }
        if is_data {
            attrs.push_str(r#" dataField="1""#);
        }
        if axis == Some("axisPage") && !f.hidden.is_empty() {
            attrs.push_str(r#" multipleItemSelectionAllowed="1""#);
        }
        {
            use roe_model::calc::PivotLayoutMode as M;
            attrs.push_str(match sp.layout {
                M::Compact => r#" outline="1" showAll="0""#,
                M::Outline => r#" compact="0" outline="1" showAll="0""#,
                M::Tabular => r#" compact="0" showAll="0""#,
            });
            if sp.subtotals_bottom && !matches!(sp.layout, M::Tabular) && axis.is_some() {
                attrs.push_str(r#" subtotalTop="0""#);
            }
        }
        if axis.is_some() && !f.items.is_empty() {
            let mut items = format!(r#"<items count="{}">"#, f.items.len() + 1);
            for i in 0..f.items.len() {
                if f.hidden.contains(&f.items[i]) {
                    items.push_str(&format!(r#"<item h="1" x="{i}"/>"#));
                } else {
                    items.push_str(&format!(r#"<item x="{i}"/>"#));
                }
            }
            items.push_str(r#"<item t="default"/></items>"#);
            pf.push_str(&format!("<pivotField{attrs}>{items}</pivotField>"));
        } else {
            pf.push_str(&format!("<pivotField{attrs}/>"));
        }
    }
    let multi_val = n_data > 1;
    let mut row_f: Vec<i64> = sp.row_fields.iter().map(|&i| i as i64).collect();
    let mut col_f: Vec<i64> = sp.col_fields.iter().map(|&i| i as i64).collect();
    if multi_val {
        if sp.data_on_rows { row_f.push(-2); } else { col_f.push(-2); }
    }
    let fields_xml = |tag: &str, v: &Vec<i64>| -> String {
        if v.is_empty() {
            return String::new();
        }
        let mut s = format!(r#"<{tag} count="{}">"#, v.len());
        for x in v {
            s.push_str(&format!(r#"<field x="{x}"/>"#));
        }
        s.push_str(&format!("</{tag}>"));
        s
    };
    let mut page_xml = String::new();
    if !sp.page_fields.is_empty() {
        page_xml.push_str(&format!(r#"<pageFields count="{}">"#, sp.page_fields.len()));
        for &i in &sp.page_fields {
            page_xml.push_str(&format!(r#"<pageField fld="{i}" hier="-1"/>"#));
        }
        page_xml.push_str("</pageFields>");
    }
    let mut df = format!(r#"<dataFields count="{n_data}">"#);
    for d in &sp.data_fields {
        let sub = subtotal_attr(&d.agg).map(|s| format!(r#" subtotal="{s}""#)).unwrap_or_default();
        df.push_str(&format!(
            r#"<dataField name="{}" fld="{}"{} baseField="0" baseItem="0"/>"#,
            esc(&d.name), d.fld, sub
        ));
    }
    df.push_str("</dataFields>");
    let levels = sp.col_fields.len() + if multi_val && !sp.data_on_rows { 1 } else { 0 };
    let first_data_row = if levels == 0 { 1 } else { levels + 1 };
    let first_data_col = sp.row_fields.len().max(1);
    let mut totals = String::new();
    {
        use roe_model::calc::PivotLayoutMode as M;
        totals.push_str(match sp.layout {
            M::Compact => r#" outline="1" outlineData="1""#,
            M::Outline => r#" compact="0" compactData="0" outline="1" outlineData="1""#,
            M::Tabular => r#" compact="0" compactData="0""#,
        });
    }
    if !sp.row_grand_totals {
        totals.push_str(r#" rowGrandTotals="0""#);
    }
    if !sp.col_grand_totals {
        totals.push_str(r#" colGrandTotals="0""#);
    }
    let on_rows = if sp.data_on_rows && multi_val { r#" dataOnRows="1""# } else { "" };
    Some(format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<pivotTableDefinition xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\" xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\" name=\"{}\" cacheId=\"{}\" applyNumberFormats=\"0\" applyBorderFormats=\"0\" applyFontFormats=\"0\" applyPatternFormats=\"0\" applyAlignmentFormats=\"0\" applyWidthHeightFormats=\"1\" dataCaption=\"值\" updatedVersion=\"4\" minRefreshableVersion=\"3\" useAutoFormatting=\"1\" itemPrintTitles=\"1\" createdVersion=\"4\" indent=\"0\" multipleFieldFilters=\"0\"{}{}><location ref=\"{}\" firstHeaderRow=\"1\" firstDataRow=\"{}\" firstDataCol=\"{}\"/><pivotFields count=\"{}\">{}</pivotFields>{}{}{}{}<pivotTableStyleInfo name=\"{}\" showRowHeaders=\"1\" showColHeaders=\"1\" showRowStripes=\"0\" showColStripes=\"0\" showLastColumn=\"1\"/></pivotTableDefinition>",
        esc(&sp.name), sp.cache_id, totals, on_rows, esc(&sp.location_ref), first_data_row, first_data_col,
        sp.fields.len(), pf, fields_xml("rowFields", &row_f), fields_xml("colFields", &col_f), page_xml, df,
        esc(&sp.style_name)
    ))
}

const REL_HEAD: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">";

/// xl/pivotTables/_rels/pivotTableN.xml.rels:指向 pivotCacheDefinitionN
pub fn pivot_table_rels_xml(cache_no: usize) -> String {
    format!(
        r#"{REL_HEAD}<Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/pivotCacheDefinition" Target="../pivotCache/pivotCacheDefinition{cache_no}.xml"/></Relationships>"#
    )
}

/// sheetN.xml.rels 中追加的一条关系(sheet -> pivotTable)
pub fn sheet_pivot_rel(rid: &str, table_no: usize) -> String {
    format!(
        r#"<Relationship Id="{rid}" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/pivotTable" Target="../pivotTables/pivotTable{table_no}.xml"/>"#
    )
}

/// workbook.xml.rels 中追加的一条关系(workbook -> pivotCacheDefinition)
pub fn workbook_pivot_cache_rel(rid: &str, cache_no: usize) -> String {
    format!(
        r#"<Relationship Id="{rid}" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/pivotCacheDefinition" Target="pivotCache/pivotCacheDefinition{cache_no}.xml"/>"#
    )
}

/// workbook.xml 的 <pivotCaches> 片段;entries = (cacheId, rId)。空则返回空串。
pub fn workbook_pivot_caches_xml(entries: &[(u32, String)]) -> String {
    if entries.is_empty() {
        return String::new();
    }
    let mut s = String::from("<pivotCaches>");
    for (id, rid) in entries {
        s.push_str(&format!(r#"<pivotCache cacheId="{id}" r:id="{rid}"/>"#));
    }
    s.push_str("</pivotCaches>");
    s
}

/// 在 [Content_Types].xml 末尾追加 n 组 pivotTable + pivotCacheDefinition 的 Override。
pub fn append_pivot_content_types(ct: String, n: usize) -> String {
    if n == 0 {
        return ct;
    }
    let mut add = String::new();
    for i in 1..=n {
        add.push_str(&format!(
            r#"<Override PartName="/xl/pivotTables/pivotTable{i}.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.pivotTable+xml"/><Override PartName="/xl/pivotCache/pivotCacheDefinition{i}.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.pivotCacheDefinition+xml"/>"#
        ));
    }
    match ct.rfind("</Types>") {
        Some(pos) => format!("{}{}{}", &ct[..pos], add, &ct[pos..]),
        None => ct,
    }
}

// ─── 从 Sheet/PivotMeta 构造写出规格(所有降级判断集中在此) ───────────────────

use roe_model::calc::{CellValue, Sheet};

/// 0-indexed 列号 -> 字母(0 -> A, 26 -> AA)
pub fn col_letters(c: u32) -> String {
    let mut n = c + 1;
    let mut s = String::new();
    while n > 0 {
        let r = (n - 1) % 26;
        s.insert(0, (b'A' + r as u8) as char);
        n = (n - 1) / 26;
    }
    s
}

fn parse_cell(s: &str) -> Option<(u32, u32)> {
    let letters: String = s.chars().take_while(|c| c.is_ascii_alphabetic()).collect();
    let digits = &s[letters.len()..];
    if letters.is_empty() || digits.is_empty() || !digits.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let mut col: u32 = 0;
    for ch in letters.chars() {
        col = col.checked_mul(26)?.checked_add(ch.to_ascii_uppercase() as u32 - 'A' as u32 + 1)?;
    }
    let row: u32 = digits.parse().ok()?;
    if row == 0 {
        return None;
    }
    Some((row - 1, col - 1))
}

/// "A1:H201"(允许 $)-> (r1, c1, r2, c2),0-indexed,含端点
pub fn parse_range(s: &str) -> Option<(u32, u32, u32, u32)> {
    let t = s.replace('$', "");
    let (a, b) = t.split_once(':')?;
    let (r1, c1) = parse_cell(a)?;
    let (r2, c2) = parse_cell(b)?;
    if r2 < r1 || c2 < c1 {
        return None;
    }
    Some((r1, c1, r2, c2))
}

fn range_ref(r1: u32, c1: u32, r2: u32, c2: u32) -> String {
    format!("{}{}:{}{}", col_letters(c1), r1 + 1, col_letters(c2), r2 + 1)
}

fn base_value(v: &CellValue) -> &CellValue {
    match v {
        CellValue::Formula { cached, .. } => base_value(cached.as_ref()),
        o => o,
    }
}

#[derive(Default, Clone, Copy)]
struct ColKind {
    has_num: bool,
    has_text: bool,
    has_other: bool,
}

impl ColKind {
    fn numeric(&self) -> bool {
        self.has_num && !self.has_text && !self.has_other
    }
    fn text_only(&self) -> bool {
        !self.has_num && !self.has_other
    }
}

/// 为 sheets[sheet_idx] 的透视表构造写出规格。ordinal 从 1 起,用作 cacheId 与缺省名后缀。
/// 任何一项不满足即返回 None,调用方把该 sheet 当普通表格保存。
pub fn build_spec(sheets: &[Sheet], sheet_idx: usize, ordinal: u32) -> Option<PivotWriteSpec> {
    let sheet = sheets.get(sheet_idx)?;
    let meta = sheet.pivot.as_ref()?;
    let src = sheets.iter().find(|s| s.name == meta.source_sheet)?;
    let (rr1, rc1, rr2, rc2) = meta.cells_rect?;
    // location 只含主体(行列表头+数据),不含页字段区:起点 = base_row + 页字段数(与载入侧 lr1 - nf 互逆)
    let rr1 = {
        let top = meta.base_row + meta.filter_fields.len() as u32;
        if !meta.filter_fields.is_empty() && top <= rr2 { top } else { rr1 }
    };

    let source_ref = match &meta.source_ref {
        Some(r) if !r.is_empty() => r.clone(),
        _ => {
            let (mr, mc) = src.cells.used_bounds()?;
            format!("A1:{}{}", col_letters(mc), mr + 1)
        }
    };
    let (r1, c1, r2, c2) = parse_range(&source_ref)?;
    if r2 <= r1 || c2 - c1 > 1000 {
        return None;
    }

    // 表头:非空、不重名
    let mut headers: Vec<String> = Vec::new();
    for c in c1..=c2 {
        let h = base_value(&src.cells.get(r1, c)).to_display_string();
        if h.trim().is_empty() || headers.contains(&h) {
            return None;
        }
        headers.push(h);
    }

    // 各列类型
    let mut kinds: Vec<ColKind> = Vec::new();
    for c in c1..=c2 {
        let mut k = ColKind::default();
        for r in (r1 + 1)..=r2 {
            match base_value(&src.cells.get(r, c)) {
                CellValue::Empty => {}
                CellValue::Number(_) => k.has_num = true,
                CellValue::Text(_) | CellValue::RichText(_) => k.has_text = true,
                _ => k.has_other = true,
            }
        }
        kinds.push(k);
    }

    let idx_of = |n: &str| headers.iter().position(|h| h == n);
    let row_fields = meta.row_field_names.iter().map(|n| idx_of(n)).collect::<Option<Vec<_>>>()?;
    let col_fields = meta.col_field_names.iter().map(|n| idx_of(n)).collect::<Option<Vec<_>>>()?;
    let page_fields = meta.filter_fields.iter().map(|f| idx_of(&f.name)).collect::<Option<Vec<_>>>()?;

    // 轴字段不得重复使用,且所在列必须是纯文本
    let mut axis_all: Vec<usize> = Vec::new();
    axis_all.extend(&row_fields);
    axis_all.extend(&col_fields);
    axis_all.extend(&page_fields);
    let mut uniq = axis_all.clone();
    uniq.sort_unstable();
    uniq.dedup();
    if uniq.len() != axis_all.len() || axis_all.iter().any(|&i| !kinds[i].text_only()) {
        return None;
    }

    // 值字段
    let mut used_names: Vec<String> = headers.clone();
    let mut data_fields: Vec<PivotDataSpec> = Vec::new();
    for v in &meta.value_fields {
        let fld = idx_of(v.source_field.as_ref()?)?;
        let agg = v.agg.clone().unwrap_or_else(|| meta.agg.clone());
        if agg != "count" && !kinds[fld].numeric() {
            return None;
        }
        let mut name = if v.name.is_empty() { format!("{}的值", headers[fld]) } else { v.name.clone() };
        while used_names.contains(&name) {
            name.push(' ');
        }
        used_names.push(name.clone());
        data_fields.push(PivotDataSpec { name, fld, agg });
    }
    if data_fields.is_empty() {
        return None;
    }

    // 字段规格:轴字段带去重值(源数据首次出现顺序)
    let mut fields: Vec<PivotFieldSpec> = Vec::new();
    for (i, h) in headers.iter().enumerate() {
        let mut items: Vec<String> = Vec::new();
        if axis_all.contains(&i) {
            for r in (r1 + 1)..=r2 {
                let v = base_value(&src.cells.get(r, c1 + i as u32)).to_display_string();
                if !v.is_empty() && !items.contains(&v) {
                    items.push(v);
                }
            }
        }
        let hidden: Vec<String> = match meta.field_filters.get(h) {
            Some(allowed) if !allowed.is_empty() => items.iter().filter(|v| !allowed.contains(v)).cloned().collect(),
            _ => Vec::new(),
        };
        fields.push(PivotFieldSpec { name: h.clone(), items, numeric: kinds[i].numeric(), hidden });
    }

    Some(PivotWriteSpec {
        name: meta.name.clone().filter(|n| !n.is_empty()).unwrap_or_else(|| format!("PivotTable{ordinal}")),
        cache_id: ordinal,
        source_sheet: src.name.clone(),
        source_ref: range_ref(r1, c1, r2, c2),
        fields,
        row_fields,
        col_fields,
        page_fields,
        data_fields,
        data_on_rows: meta.data_on_rows,
        location_ref: range_ref(rr1, rc1, rr2, rc2),
        style_name: meta.style_name.clone().filter(|n| !n.is_empty()).unwrap_or_else(|| "PivotStyleLight16".to_string()),
        // PivotMeta 注释:row_grand_totals 对应 xlsx colGrandTotals,反之亦然,此处交叉映射
        row_grand_totals: meta.col_grand_totals,
        col_grand_totals: meta.row_grand_totals,
        layout: meta.layout_mode.clone(),
        subtotals_bottom: meta.subtotals_bottom,
    })
}

// ─── 切片器写出(v373):slicerCache / slicers / drawing 锚点 / 各处挂接 ───────────────

/// 一个可写出的切片器(已确认其透视表写出、字段为文本轴字段)。
pub struct SlicerWrite {
    pub cache_no: usize,
    pub cache_name: String,
    pub name: String,
    pub field: String,
    pub caption: String,
    pub style: String,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub pivot_name: String,
    pub tab_id: usize,
    pub cache_id: u32,
    /// (sharedItems 下标, 是否选中);下标即 PivotFieldSpec.items 的顺序
    pub items: Vec<(usize, bool)>,
}

/// 为某透视表 sheet 构造可写出的切片器。数值字段/无候选项的字段跳过。
/// cache_no 为工作簿内全局编号(累加);used 用于保证 slicerCache/slicer 名称唯一。
pub fn build_slicers(
    sheets: &[Sheet],
    sheet_idx: usize,
    sp: &PivotWriteSpec,
    cache_no: &mut usize,
    used: &mut std::collections::HashSet<String>,
) -> Vec<SlicerWrite> {
    let Some(meta) = sheets.get(sheet_idx).and_then(|s| s.pivot.as_ref()) else { return Vec::new() };
    let mut out = Vec::new();
    for sl in &meta.slicers {
        let Some(fi) = sp.fields.iter().position(|f| f.name == sl.field) else { continue };
        let f = &sp.fields[fi];
        if f.numeric || f.items.is_empty() {
            continue;
        }
        let sel: Vec<String> = match meta.field_filters.get(&sl.field) {
            Some(v) => v.clone(),
            None => meta.filter_fields.iter().find(|p| p.name == sl.field)
                .map(|p| p.selected_values.clone()).unwrap_or_default(),
        };
        let items: Vec<(usize, bool)> = f.items.iter().enumerate()
            .map(|(i, t)| (i, sel.is_empty() || sel.contains(t))).collect();
        *cache_no += 1;
        let safe: String = sl.field.chars().map(|c| if c.is_alphanumeric() || c == '_' { c } else { '_' }).collect();
        let mut cache_name = format!("Slicer_{safe}");
        if !used.insert(format!("c:{}", cache_name.to_lowercase())) {
            cache_name = format!("{cache_name}_{}", *cache_no);
            used.insert(format!("c:{}", cache_name.to_lowercase()));
        }
        let mut name = sl.field.clone();
        if !used.insert(format!("n:{}", name.to_lowercase())) {
            name = format!("{} {}", sl.field, *cache_no);
            used.insert(format!("n:{}", name.to_lowercase()));
        }
        out.push(SlicerWrite {
            cache_no: *cache_no,
            cache_name,
            name,
            field: sl.field.clone(),
            caption: sl.caption.clone().filter(|c| !c.is_empty()).unwrap_or_else(|| sl.field.clone()),
            style: sl.style.clone().filter(|c| !c.is_empty()).unwrap_or_else(|| "SlicerStyleLight1".to_string()),
            x: sl.x, y: sl.y, w: sl.w, h: sl.h,
            pivot_name: sp.name.clone(),
            tab_id: sheet_idx + 1,
            cache_id: sp.cache_id,
            items,
        });
    }
    out
}

/// xl/slicerCaches/slicerCacheN.xml
pub fn slicer_cache_xml(s: &SlicerWrite) -> String {
    let mut items = String::new();
    for (x, on) in &s.items {
        if *on { items.push_str(&format!(r#"<i x="{x}" s="1"/>"#)); } else { items.push_str(&format!(r#"<i x="{x}"/>"#)); }
    }
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<slicerCacheDefinition xmlns=\"http://schemas.microsoft.com/office/spreadsheetml/2009/9/main\" xmlns:mc=\"http://schemas.openxmlformats.org/markup-compatibility/2006\" mc:Ignorable=\"x\" xmlns:x=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\" name=\"{}\" sourceName=\"{}\"><pivotTables><pivotTable tabId=\"{}\" name=\"{}\"/></pivotTables><data><tabular pivotCacheId=\"{}\"><items count=\"{}\">{}</items></tabular></data></slicerCacheDefinition>",
        esc(&s.cache_name), esc(&s.field), s.tab_id, esc(&s.pivot_name), s.cache_id, s.items.len(), items
    )
}

/// xl/slicers/slicerN.xml:一张 sheet 一个部件,列该 sheet 全部切片器。
pub fn slicers_part_xml(list: &[SlicerWrite]) -> String {
    let mut body = String::new();
    for s in list {
        body.push_str(&format!(
            r#"<slicer name="{}" cache="{}" caption="{}" style="{}" rowHeight="193675"/>"#,
            esc(&s.name), esc(&s.cache_name), esc(&s.caption), esc(&s.style)
        ));
    }
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<slicers xmlns=\"http://schemas.microsoft.com/office/spreadsheetml/2009/9/main\" xmlns:mc=\"http://schemas.openxmlformats.org/markup-compatibility/2006\" mc:Ignorable=\"x\" xmlns:x=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\">{body}</slicers>"
    )
}

/// drawing 里的切片器锚点:absoluteAnchor + mc:AlternateContent(Choice=slicer graphicFrame,Fallback=提示形状)。
pub fn slicer_anchor_xml(s: &SlicerWrite, shape_id: usize) -> String {
    let x = (s.x as f64 * 12700.0).round() as i64;
    let y = (s.y as f64 * 12700.0).round() as i64;
    let cx = (s.w as f64 * 12700.0).round() as i64;
    let cy = (s.h as f64 * 12700.0).round() as i64;
    let id = shape_id;
    let name = esc(&s.name);
    format!(
        r##"<xdr:absoluteAnchor><xdr:pos x="{x}" y="{y}"/><xdr:ext cx="{cx}" cy="{cy}"/><mc:AlternateContent xmlns:mc="http://schemas.openxmlformats.org/markup-compatibility/2006"><mc:Choice xmlns:a14="http://schemas.microsoft.com/office/drawing/2010/main" Requires="a14"><xdr:graphicFrame><xdr:nvGraphicFramePr><xdr:cNvPr id="{id}" name="{name}"/><xdr:cNvGraphicFramePr/></xdr:nvGraphicFramePr><xdr:xfrm><a:off x="0" y="0"/><a:ext cx="0" cy="0"/></xdr:xfrm><a:graphic><a:graphicData uri="http://schemas.microsoft.com/office/drawing/2010/slicer"><sle:slicer xmlns:sle="http://schemas.microsoft.com/office/drawing/2010/slicer" name="{name}"/></a:graphicData></a:graphic></xdr:graphicFrame></mc:Choice><mc:Fallback><xdr:sp macro="" textlink=""><xdr:nvSpPr><xdr:cNvPr id="0" name=""/><xdr:cNvSpPr><a:spLocks noTextEdit="1"/></xdr:cNvSpPr></xdr:nvSpPr><xdr:spPr><a:xfrm><a:off x="{x}" y="{y}"/><a:ext cx="{cx}" cy="{cy}"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom><a:solidFill><a:prstClr val="white"/></a:solidFill><a:ln w="1"><a:solidFill><a:prstClr val="green"/></a:solidFill></a:ln></xdr:spPr><xdr:txBody><a:bodyPr vertOverflow="clip" horzOverflow="clip"/><a:lstStyle/><a:p><a:r><a:rPr sz="1100"/><a:t>This shape represents a slicer. Slicers are not supported in this version.</a:t></a:r></a:p></xdr:txBody></xdr:sp></mc:Fallback></mc:AlternateContent><xdr:clientData/></xdr:absoluteAnchor>"##
    )
}

/// workbook.xml 的 extLst(x14:slicerCaches);rids 为各 slicerCache 的关系 id。
pub fn workbook_slicer_caches_xml(rids: &[String]) -> String {
    if rids.is_empty() { return String::new(); }
    let mut s = String::from(r##"<extLst><ext uri="{BBE1A952-AA13-448e-AADC-164F8A28A991}" xmlns:x14="http://schemas.microsoft.com/office/spreadsheetml/2009/9/main"><x14:slicerCaches>"##);
    for r in rids { s.push_str(&format!(r#"<x14:slicerCache r:id="{r}"/>"#)); }
    s.push_str("</x14:slicerCaches></ext></extLst>");
    s
}

/// 追加 slicerCache / slicer 的 Override,以及仅含切片器的 sheet 所需的 drawing Override
/// (drawings_before = 已登记的 drawing 数,extra_drawings = 多出来的个数)。
pub fn append_slicer_content_types(
    ct: String, n_caches: usize, n_parts: usize, drawings_before: usize, extra_drawings: usize,
) -> String {
    if n_caches == 0 && n_parts == 0 && extra_drawings == 0 { return ct; }
    let mut add = String::new();
    for i in 1..=n_caches {
        add.push_str(&format!(r#"<Override PartName="/xl/slicerCaches/slicerCache{i}.xml" ContentType="application/vnd.ms-excel.slicerCache+xml"/>"#));
    }
    for i in 1..=n_parts {
        add.push_str(&format!(r#"<Override PartName="/xl/slicers/slicer{i}.xml" ContentType="application/vnd.ms-excel.slicer+xml"/>"#));
    }
    for i in (drawings_before + 1)..=(drawings_before + extra_drawings) {
        add.push_str(&format!(r#"<Override PartName="/xl/drawings/drawing{i}.xml" ContentType="application/vnd.openxmlformats-officedocument.drawing+xml"/>"#));
    }
    match ct.rfind("</Types>") {
        Some(pos) => format!("{}{}{}", &ct[..pos], add, &ct[pos..]),
        None => ct,
    }
}

/// workbook.xml:登记 definedName Slicer_xxx = #N/A(WPS/Excel 样本均有)。
pub fn inject_defined_names(xml: String, names: &[String]) -> String {
    if names.is_empty() { return xml; }
    let items: String = names.iter().map(|n| format!(r##"<definedName name="{}">#N/A</definedName>"##, esc(n))).collect();
    if let Some(pos) = xml.find("</definedNames>") {
        format!("{}{}{}", &xml[..pos], items, &xml[pos..])
    } else if let Some(pos) = xml.find("</sheets>") {
        let p = pos + "</sheets>".len();
        format!("{}<definedNames>{}</definedNames>{}", &xml[..p], items, &xml[p..])
    } else {
        xml
    }
}

/// sheet XML 最后一步:并入 x14:slicerList(已有 extLst 则追加其内,否则新建),并确保声明 xmlns:r。
pub fn inject_slicer_list(xml: String, rid: &str) -> String {
    let ext = format!(
        r##"<ext uri="{{A8765BA9-456A-4dab-B4F3-ACF838C121DE}}" xmlns:x14="http://schemas.microsoft.com/office/spreadsheetml/2009/9/main"><x14:slicerList><x14:slicer r:id="{rid}"/></x14:slicerList></ext>"##
    );
    let mut out = if let Some(pos) = xml.rfind("</extLst></worksheet>") {
        format!("{}{}{}", &xml[..pos], ext, &xml[pos..])
    } else if let Some(pos) = xml.rfind("</worksheet>") {
        format!("{}<extLst>{}</extLst>{}", &xml[..pos], ext, &xml[pos..])
    } else {
        xml
    };
    if !out.contains("xmlns:r=") {
        out = out.replacen(
            r#"<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main">"#,
            r#"<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships">"#,
            1,
        );
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sl_sample() -> SlicerWrite {
        SlicerWrite {
            cache_no: 1, cache_name: "Slicer_Category".into(), name: "Category".into(), field: "Category".into(),
            caption: "Category".into(), style: "SlicerStyleLight1".into(),
            x: 10.0, y: 20.0, w: 140.0, h: 200.0,
            pivot_name: "PivotTable1".into(), tab_id: 2, cache_id: 1,
            items: vec![(0, true), (1, false), (2, true)],
        }
    }

    #[test]
    fn slicer_parts_xml_shape() {
        let s = sl_sample();
        let c = slicer_cache_xml(&s);
        assert!(c.contains(r#"name="Slicer_Category" sourceName="Category""#), "{c}");
        assert!(c.contains(r#"<pivotTable tabId="2" name="PivotTable1"/>"#), "{c}");
        assert!(c.contains(r#"pivotCacheId="1""#) && c.contains(r#"<items count="3">"#), "{c}");
        assert!(c.contains(r#"<i x="0" s="1"/>"#) && c.contains(r#"<i x="1"/>"#) && c.contains(r#"<i x="2" s="1"/>"#), "{c}");
        let p = slicers_part_xml(&[s]);
        assert!(p.contains(r#"<slicer name="Category" cache="Slicer_Category" caption="Category" style="SlicerStyleLight1""#), "{p}");
    }

    #[test]
    fn slicer_anchor_has_slicer_uri_and_emu() {
        let a = slicer_anchor_xml(&sl_sample(), 5);
        assert!(a.contains("drawing/2010/slicer") && a.contains(r#"<xdr:pos x="127000" y="254000"/>"#), "{a}");
        assert!(a.contains(r#"<xdr:cNvPr id="5" name="Category"/>"#), "{a}");
    }

    #[test]
    fn slicer_injections() {
        // sheet:已有 extLst 并入;无 extLst 则新建
        let a = inject_slicer_list("<worksheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\"><extLst><ext uri=\"x\"/></extLst></worksheet>".into(), "rIdSl1");
        assert!(a.matches("<extLst>").count() == 1 && a.contains("x14:slicerList") && a.contains("xmlns:r="), "{a}");
        let b = inject_slicer_list("<worksheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\"><sheetData/></worksheet>".into(), "rIdSl1");
        assert!(b.contains("<extLst><ext uri=\"{A8765BA9") && b.ends_with("</extLst></worksheet>"), "{b}");
        // workbook:无 definedNames 则新建在 </sheets> 之后;有则追加
        let n = vec!["Slicer_Category".to_string()];
        let w1 = inject_defined_names("<workbook><sheets/></workbook>".replace("<sheets/>", "<sheets></sheets>"), &n);
        assert!(w1.contains("</sheets><definedNames><definedName name=\"Slicer_Category\">#N/A</definedName></definedNames>"), "{w1}");
        let w2 = inject_defined_names("<workbook><sheets></sheets><definedNames><definedName name=\"A\">1</definedName></definedNames></workbook>".into(), &n);
        assert!(w2.matches("<definedNames>").count() == 1 && w2.contains("Slicer_Category"), "{w2}");
        // Content_Types
        let ct = append_slicer_content_types("<Types></Types>".into(), 2, 1, 3, 1);
        assert!(ct.contains("slicerCache2.xml") && ct.contains("slicer1.xml") && ct.contains("drawing4.xml") && !ct.contains("drawing3.xml"), "{ct}");
    }

    #[test]
    fn hidden_items_written_as_h1_on_axis() {
        let mut sp = sample();
        let ri = sp.row_fields[0];
        let hidden_val = sp.fields[ri].items[1].clone();
        sp.fields[ri].hidden = vec![hidden_val];
        let xml = pivot_table_xml(&sp).expect("xml");
        assert!(xml.contains(r#"<item h="1" x="1"/>"#), "{xml}");
        assert!(xml.contains(r#"<item x="0"/>"#), "{xml}");
    }

    #[test]
    fn hidden_page_field_gets_multiple_selection_flag() {
        let mut sp = sample();
        // sample() 无页字段:把第一个行字段挪成页字段,保证测试真正执行
        let pi = sp.row_fields.remove(0);
        sp.page_fields.push(pi);
        assert!(!sp.fields[pi].items.is_empty(), "页字段需有候选项");
        let v = sp.fields[pi].items[0].clone();
        sp.fields[pi].hidden = vec![v];
        let xml = pivot_table_xml(&sp).expect("xml");
        assert!(xml.contains("multipleItemSelectionAllowed=\"1\""), "{xml}");
    }

    fn sample() -> PivotWriteSpec {
        let f = |n: &str, items: &[&str], numeric: bool| PivotFieldSpec {
            name: n.to_string(),
            items: items.iter().map(|s| s.to_string()).collect(),
            numeric,
            hidden: vec![],
        };
        PivotWriteSpec {
            name: "数据透视表1".into(),
            cache_id: 1,
            source_sheet: "pivot_test".into(),
            source_ref: "A1:D201".into(),
            fields: vec![
                f("Region", &[], false),
                f("Category", &["食品", "电子", "服装"], false),
                f("Color", &["红", "蓝"], false),
                f("Sales", &[], true),
            ],
            row_fields: vec![1],
            col_fields: vec![2],
            page_fields: vec![],
            data_fields: vec![PivotDataSpec { name: "Sales的Sum".into(), fld: 3, agg: "sum".into() }],
            data_on_rows: false,
            location_ref: "A3:E8".into(),
            style_name: "PivotStyleLight20".into(),
            row_grand_totals: true,
            layout: Default::default(),
            subtotals_bottom: false,
            col_grand_totals: true,
        }
    }

    #[test]
    fn xml_round_trips_through_our_parsers() {
        let sp = sample();
        let cache = cache_definition_xml(&sp).expect("cache");
        let pt = pivot_table_xml(&sp).expect("pt");
        let (names, _items, sheet, rf) = crate::ooxml::pivot::parse_cache_definition_full(&cache);
        assert_eq!(names, vec!["Region", "Category", "Color", "Sales"]);
        assert_eq!(sheet.as_deref(), Some("pivot_test"));
        assert_eq!(rf.as_deref(), Some("A1:D201"));
        let (n, st) = crate::ooxml::pivot::parse_pivot_table_info(&pt);
        assert_eq!(n.as_deref(), Some("数据透视表1"));
        assert_eq!(st.as_deref(), Some("PivotStyleLight20"));
        let cfg = crate::ooxml::pivot::extract_pivot_config(&pt, &names).expect("cfg");
        assert_eq!(cfg.row_fields, vec!["Category"]);
        assert_eq!(cfg.col_fields, vec!["Color"]);
        assert_eq!(cfg.value_fields[0].0, "Sales");
    }

    #[test]
    fn structure_matches_wps_sample_shape() {
        let sp = sample();
        let pt = pivot_table_xml(&sp).unwrap();
        assert!(pt.contains(r#"<location ref="A3:E8" firstHeaderRow="1" firstDataRow="2" firstDataCol="1"/>"#));
        assert!(pt.contains(r#"<pivotField axis="axisRow" compact="0" outline="1" showAll="0"><items count="4"><item x="0"/><item x="1"/><item x="2"/><item t="default"/></items></pivotField>"#));
        assert!(pt.contains(r#"<pivotField dataField="1" compact="0" outline="1" showAll="0"/>"#));
        assert!(pt.contains(r#"<rowFields count="1"><field x="1"/></rowFields>"#));
        assert!(pt.contains(r#"<colFields count="1"><field x="2"/></colFields>"#));
        assert!(pt.contains(r#"<dataField name="Sales的Sum" fld="3" baseField="0" baseItem="0"/>"#));
        let cache = cache_definition_xml(&sp).unwrap();
        assert!(cache.contains(r#"saveData="0" refreshOnLoad="1""#));
        assert!(cache.contains(r#"<x14:pivotCacheDefinition pivotCacheId=""#), "缺 x14 扩展: {cache}");
        assert!(!cache.contains("r:id=\"rId"));
    }

    #[test]
    fn two_values_append_minus_two_and_level() {
        let mut sp = sample();
        sp.fields.push(PivotFieldSpec { name: "Qty".into(), items: vec![], numeric: true, hidden: vec![] });
        sp.data_fields.push(PivotDataSpec { name: "Qty的Avg".into(), fld: 4, agg: "mean".into() });
        let pt = pivot_table_xml(&sp).unwrap();
        assert!(pt.contains(r#"<colFields count="2"><field x="2"/><field x="-2"/></colFields>"#));
        assert!(pt.contains(r#"firstDataRow="3""#));
        assert!(pt.contains(r#"subtotal="average""#));
    }

    #[test]
    fn invalid_spec_degrades_to_none() {
        let mut sp = sample();
        sp.data_fields.clear();
        assert!(pivot_table_xml(&sp).is_none() && cache_definition_xml(&sp).is_none());
        let mut sp = sample();
        sp.row_fields = vec![9];
        assert!(pivot_table_xml(&sp).is_none());
        let mut sp = sample();
        sp.row_fields = vec![3]; // 数值字段不能做轴字段
        assert!(pivot_table_xml(&sp).is_none());
    }

    #[test]
    fn fragments_and_content_types() {
        let ct = "<Types><Default Extension=\"xml\"/></Types>".to_string();
        let out = append_pivot_content_types(ct.clone(), 2);
        assert!(out.ends_with("</Types>"));
        assert_eq!(out.matches("pivotTable+xml").count(), 2);
        assert_eq!(out.matches("pivotCacheDefinition+xml").count(), 2);
        assert_eq!(append_pivot_content_types(ct.clone(), 0), ct);
        assert_eq!(workbook_pivot_caches_xml(&[]), "");
        assert_eq!(
            workbook_pivot_caches_xml(&[(1, "rId5".into())]),
            r#"<pivotCaches><pivotCache cacheId="1" r:id="rId5"/></pivotCaches>"#
        );
        assert!(pivot_table_rels_xml(2).contains("../pivotCache/pivotCacheDefinition2.xml"));
        assert!(sheet_pivot_rel("rIdPv1", 1).contains("../pivotTables/pivotTable1.xml"));
        assert!(workbook_pivot_cache_rel("rId5", 1).contains("pivotCache/pivotCacheDefinition1.xml"));
        assert_eq!(esc("a&b<\"c\">"), "a&amp;b&lt;&quot;c&quot;&gt;");
    }
}

#[cfg(test)]
mod build_spec_tests {
    use super::*;
    use roe_model::calc::{PivotFieldDef, PivotMeta};

    fn mk() -> Vec<Sheet> {
        let mut src = Sheet::default();
        src.name = "src".into();
        let rows: [(&str, &str, f64); 3] = [("东区", "食品", 100.0), ("南区", "电子", 200.0), ("东区", "电子", 50.0)];
        for (c, h) in ["Region", "Category", "Sales"].iter().enumerate() {
            src.cells.set(0, c as u32, CellValue::Text(h.to_string()));
        }
        for (i, (a, b, n)) in rows.iter().enumerate() {
            let r = i as u32 + 1;
            src.cells.set(r, 0, CellValue::Text(a.to_string()));
            src.cells.set(r, 1, CellValue::Text(b.to_string()));
            src.cells.set(r, 2, CellValue::Number(*n));
        }
        let mut pv = Sheet::default();
        pv.name = "pv".into();
        pv.pivot = Some(PivotMeta {
            source_sheet: "src".into(),
            agg: "sum".into(),
            row_field_names: vec!["Category".into()],
            value_fields: vec![PivotFieldDef {
                name: "Sales的Sum".into(),
                selected_values: vec![],
                agg: Some("sum".into()),
                source_field: Some("Sales".into()),
            }],
            cells_rect: Some((2, 0, 5, 2)),
            row_grand_totals: true,
            col_grand_totals: false,
            ..Default::default()
        });
        vec![pv, src]
    }

    #[test]
    fn build_ok_and_feeds_writers() {
        let sheets = mk();
        let sp = build_spec(&sheets, 0, 1).expect("spec");
        assert_eq!(sp.source_ref, "A1:C4");
        assert_eq!(sp.location_ref, "A3:C6");
        assert_eq!(sp.name, "PivotTable1");
        assert_eq!(sp.style_name, "PivotStyleLight16");
        assert_eq!(sp.cache_id, 1);
        assert_eq!(sp.row_fields, vec![1]);
        assert_eq!(sp.fields[1].items, vec!["食品", "电子"]);
        assert!(sp.fields[2].numeric && !sp.fields[0].numeric);
        assert_eq!(sp.data_fields[0].fld, 2);
        // 交叉映射:meta.col_grand_totals=false -> xlsx rowGrandTotals=0
        assert!(!sp.row_grand_totals && sp.col_grand_totals);
        assert!(pivot_table_xml(&sp).is_some() && cache_definition_xml(&sp).is_some());
        assert!(build_spec(&sheets, 1, 1).is_none(), "源 sheet 本身无 pivot");
    }

    #[test]
    fn degrade_cases_return_none() {
        let mut s = mk();
        s[0].pivot.as_mut().unwrap().source_sheet = "nope".into();
        assert!(build_spec(&s, 0, 1).is_none());
        let mut s = mk();
        s[0].pivot.as_mut().unwrap().cells_rect = None;
        assert!(build_spec(&s, 0, 1).is_none());
        let mut s = mk();
        s[0].pivot.as_mut().unwrap().row_field_names = vec!["Sales".into()];
        assert!(build_spec(&s, 0, 1).is_none(), "数值列不能做轴字段");
        let mut s = mk();
        s[0].pivot.as_mut().unwrap().row_field_names = vec!["Nope".into()];
        assert!(build_spec(&s, 0, 1).is_none());
        let mut s = mk();
        s[0].pivot.as_mut().unwrap().value_fields[0].source_field = None;
        assert!(build_spec(&s, 0, 1).is_none());
        let mut s = mk();
        s[1].cells.set(0, 2, CellValue::Text("Region".into()));
        assert!(build_spec(&s, 0, 1).is_none(), "表头重名");
        let mut s = mk();
        s[0].pivot.as_mut().unwrap().value_fields[0].source_field = Some("Region".into());
        assert!(build_spec(&s, 0, 1).is_none(), "sum 的源列非数值");
    }

    #[test]
    fn explicit_ref_name_style_and_name_collision() {
        let mut s = mk();
        {
            let m = s[0].pivot.as_mut().unwrap();
            m.source_ref = Some("$A$1:$C$4".into());
            m.name = Some("数据透视表1".into());
            m.style_name = Some("PivotStyleLight20".into());
            m.value_fields[0].name = "Sales".into(); // 与源字段同名
        }
        let sp = build_spec(&s, 0, 2).unwrap();
        assert_eq!(sp.source_ref, "A1:C4");
        assert_eq!(sp.name, "数据透视表1");
        assert_eq!(sp.style_name, "PivotStyleLight20");
        assert_eq!(sp.cache_id, 2);
        assert_eq!(sp.data_fields[0].name, "Sales ");
    }

    #[test]
    fn range_helpers() {
        assert_eq!(col_letters(0), "A");
        assert_eq!(col_letters(25), "Z");
        assert_eq!(col_letters(26), "AA");
        assert_eq!(parse_range("A1:H201"), Some((0, 0, 200, 7)));
        assert_eq!(parse_range("$B2:$AA3"), Some((1, 1, 2, 26)));
        assert_eq!(parse_range("A1"), None);
        assert_eq!(parse_range("C3:A1"), None);
        assert_eq!(parse_range("A0:B2"), None);
    }
}

#[cfg(test)]
mod layout_roundtrip_tests {
    use super::*;
    use roe_model::calc::PivotLayoutMode as M;

    fn spec(layout: M) -> PivotWriteSpec {
        let f = |n: &str, items: &[&str], numeric: bool| PivotFieldSpec {
            name: n.to_string(),
            items: items.iter().map(|s| s.to_string()).collect(),
            numeric,
            hidden: vec![],
        };
        PivotWriteSpec {
            name: "数据透视表1".into(),
            cache_id: 1,
            source_sheet: "pivot_test".into(),
            source_ref: "A1:D201".into(),
            fields: vec![
                f("Region", &[], false),
                f("Category", &["食品", "电子", "服装"], false),
                f("Color", &["红", "蓝"], false),
                f("Sales", &[], true),
            ],
            row_fields: vec![1],
            col_fields: vec![2],
            page_fields: vec![],
            data_fields: vec![PivotDataSpec { name: "Sales的Sum".into(), fld: 3, agg: "sum".into() }],
            data_on_rows: false,
            location_ref: "A3:E8".into(),
            style_name: "PivotStyleLight20".into(),
            row_grand_totals: true,
            col_grand_totals: true,
            layout,
            subtotals_bottom: false,
        }
    }

    fn roundtrip(layout: M) -> (String, roe_model::calc::PivotMeta) {
        let xml = pivot_table_xml(&spec(layout)).expect("xml");
        let names: Vec<String> = ["Region", "Category", "Color", "Sales"].iter().map(|s| s.to_string()).collect();
        let cache: Vec<Vec<String>> = vec![
            vec![],
            vec!["食品".into(), "电子".into(), "服装".into()],
            vec!["红".into(), "蓝".into()],
            vec![],
        ];
        let meta = crate::ooxml::pivot::parse_pivot_table(&xml, &names, &cache).expect("parse");
        (xml, meta)
    }

    #[test]
    fn layout_roundtrip_outline() {
        let (xml, meta) = roundtrip(M::Outline);
        assert!(xml.contains(r#"compact="0""#) && xml.contains(r#"outline="1""#));
        assert_eq!(meta.layout_mode, M::Outline);
    }

    #[test]
    fn layout_roundtrip_compact() {
        let (xml, meta) = roundtrip(M::Compact);
        assert!(!xml.contains(r#"compact="0""#), "紧凑不应写 compact=0");
        assert!(xml.contains(r#"outline="1""#));
        assert_eq!(meta.layout_mode, M::Compact);
        assert_eq!(meta.data_col_start, 1);
    }

    #[test]
    fn layout_roundtrip_tabular() {
        let (xml, meta) = roundtrip(M::Tabular);
        assert!(xml.contains(r#"compact="0""#));
        assert!(!xml.contains(r#"outline="1""#), "表格不应写 outline=1");
        assert_eq!(meta.layout_mode, M::Tabular);
    }

    #[test]
    fn subtotals_bottom_written_and_read_back() {
        for layout in [M::Outline, M::Compact] {
            let mut sp = spec(layout);
            sp.subtotals_bottom = true;
            let xml = pivot_table_xml(&sp).expect("xml");
            assert!(xml.contains(r#"subtotalTop="0""#), "{layout:?} 应写 subtotalTop=0");
            assert!(crate::ooxml::pivot::parse_pivot_subtotals_bottom(&xml));
        }
    }

    #[test]
    fn subtotals_top_default_and_tabular_not_written() {
        for layout in [M::Outline, M::Compact] {
            let xml = pivot_table_xml(&spec(layout)).expect("xml");
            assert!(!xml.contains("subtotalTop"), "默认在上不写属性");
            assert!(!crate::ooxml::pivot::parse_pivot_subtotals_bottom(&xml));
        }
        let mut sp = spec(M::Tabular);
        sp.subtotals_bottom = true;
        let xml = pivot_table_xml(&sp).expect("xml");
        assert!(!xml.contains("subtotalTop"), "表格形式恒在组末,不写");
    }
}
