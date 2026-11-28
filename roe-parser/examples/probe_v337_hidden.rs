fn main() {
    let names = [
        "sc_data_xlsx__pivottable_double_field_filter",
        "sc_data_xlsx__pivottable_duplicated_member_filter",
        "sc_data_xlsx__pivot_table_first_header_row",
        "sc_data_xlsx__pivottable_rowcolpage_field_filter",
        "sc_data_xlsx__pivottable_string_field_filter",
        "sc_data_xlsx__tdf89139_pivot_table",
        "sc_xlsx_pivot-table__shared-group-field",
        "sc_xlsx_pivot-table__shared-nested-dategroup",
    ];
    for n in names {
        let p = format!("test_samples/xlsx/{n}.xlsx");
        let bytes = std::fs::read(&p).unwrap();
        let wb = roe_parser::ooxml::xlsx::XlsxParser::parse(&bytes).unwrap();
        println!("#### {n}");
        for sh in &wb.sheets {
            if let Some(m) = &sh.pivot {
                let mut ks: Vec<_> = m.field_filters.iter().collect();
                ks.sort();
                for (k, v) in ks {
                    let show: Vec<_> = v.iter().take(6).collect();
                    println!("  [{}] filter {} ({} 值) = {:?}", sh.name, k, v.len(), show);
                }
                let leaves = m.row_tree.children.iter().filter(|c| !c.is_subtotal).count();
                println!("  [{}] row_tree 顶层数据节点 = {}", sh.name, leaves);
            }
        }
    }
}
