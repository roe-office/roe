use std::io::Read;
fn main() {
    let names = [
        "sc_data_xlsx__pivottable_bool_field_filter",
        "sc_data_xlsx__pivottable_date_field_filter",
        "sc_data_xlsx__pivottable_double_field_filter",
        "sc_data_xlsx__pivottable_string_field_filter",
    ];
    for n in names {
        let p = format!("test_samples/xlsx/{}.xlsx", n);
        let bytes = std::fs::read(&p).unwrap();
        // 1) XML 原值:找所有 pivotTableDefinition 里的 dataOnRows
        let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes.clone())).unwrap();
        for i in 0..z.len() {
            let mut f = z.by_index(i).unwrap();
            let name = f.name().to_string();
            if name.contains("pivotTables/pivotTable") && name.ends_with(".xml") {
                let mut s = String::new();
                f.read_to_string(&mut s).unwrap();
                let tag_end = s.find("<location").unwrap_or(400).min(s.len());
                let head = &s[..tag_end.min(600)];
                let has_dor = head.contains("dataOnRows");
                println!("{} {} dataOnRows在XML里={} | {}", n, name, has_dor,
                    head.split_whitespace().filter(|t| t.starts_with("dataOnRows")||t.starts_with("dataPosition")).collect::<Vec<_>>().join(" "));
            }
        }
        // 2) 物化层
        let wb = roe_parser::ooxml::xlsx::XlsxParser::parse(&bytes).unwrap();
        for (i, sh) in wb.sheets.iter().enumerate() {
            if let Some(m) = sh.pivot.as_ref() {
                println!("  sheet{} data_on_rows={} base=({},{}) data_row_start={} row_fields={} col_fields={} filter_fields={} values={:?}",
                    i, m.data_on_rows, m.base_row, m.base_col, m.data_row_start,
                    m.row_field_names.len(), m.col_field_names.len(), m.filter_fields.len(),
                    m.value_fields.iter().map(|v| v.name.clone()).collect::<Vec<_>>());
                let r0 = m.base_row;
                for r in r0..r0 + 7 { for c in m.base_col..m.base_col + 3 {
                    println!("    cell({},{}) = {:?}", r, c, sh.cells.get(r, c));
                }}
            }
        }
    }
}
