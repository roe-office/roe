fn main() {
    let names = [
        "sc_xlsx_pivot-table__shared-group-field",
        "sc_xlsx_pivot-table__shared-nested-dategroup",
        "sc_data_xlsx__pivot_table_first_header_row",
        "sc_data_xlsx__pivottable_double_field_filter",
    ];
    for n in names {
        let bytes = std::fs::read(format!("test_samples/xlsx/{n}.xlsx")).unwrap();
        let mut sigs = std::collections::BTreeSet::new();
        for _ in 0..8 {
            let wb = roe_parser::ooxml::xlsx::XlsxParser::parse(&bytes).unwrap();
            let mut s = String::new();
            for sh in &wb.sheets {
                if let Some(m) = &sh.pivot {
                    s.push_str(&format!("{}|{:?}|", sh.name, m.row_tree.children.iter().map(|c| c.value.clone()).collect::<Vec<_>>()));
                }
                let (mut cnt, mut h) = (0u64, 0u64);
                for r in 0..60u32 { for c in 0..20u32 {
                    let v = sh.cells.get(r, c);
                    if !matches!(v, roe_model::calc::CellValue::Empty) { cnt += 1; h = h.wrapping_mul(31).wrapping_add(format!("{:?}", v).len() as u64 + r as u64 * 7 + c as u64); }
                }}
                s.push_str(&format!("{}:{}:{};", sh.name, cnt, h));
            }
            sigs.insert(s);
        }
        println!("{n}: 8次解析得到 {} 种不同结果", sigs.len());
    }
}
