fn main() {
    let p = "test_samples/xlsx/sc_data_xlsx__pivottable_bool_field_filter.xlsx";
    let wb = roe_parser::ooxml::xlsx::XlsxParser::parse(&std::fs::read(p).unwrap()).unwrap();
    let sh = &wb.sheets[0];
    let m = sh.pivot.as_ref().unwrap();
    println!("data_on_rows={} base=({},{}) filter_fields={} col_fields={} data_row_start={} value_fields={:?}",
        m.data_on_rows, m.base_row, m.base_col, m.filter_fields.len(),
        m.col_field_names.len(), m.data_row_start,
        m.value_fields.iter().map(|v| v.name.clone()).collect::<Vec<_>>());
    for r in 0..4u32 { for c in 0..3u32 {
        println!("cell({},{}) = {:?}", r, c, sh.cells.get(r, c));
    }}
}
