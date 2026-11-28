fn main() {
    let p = "test_samples/xlsx/sc_data_xlsx__pivottable_date_field_filter.xlsx";
    let wb = roe_parser::ooxml::xlsx::XlsxParser::parse(&std::fs::read(p).unwrap()).unwrap();
    for (i, sh) in wb.sheets.iter().enumerate() {
        println!("sheet{} name={} pivot={}", i, sh.name, sh.pivot.is_some());
    }
    let sh = wb.sheets.iter().find(|s| s.pivot.is_none()).unwrap();
    for r in 0..4u32 { for c in 3..6u32 {
        println!("src({},{}) = {:?} fmt={:?}", r, c, sh.cells.get(r, c),
            sh.cell_formats.get(&(r, c)).and_then(|f| f.num_format.clone()));
    }}
}
