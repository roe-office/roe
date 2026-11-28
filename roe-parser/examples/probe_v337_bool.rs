fn main() {
    let p = "test_samples/xlsx/sc_data_xlsx__pivottable_bool_field_filter.xlsx";
    let bytes = std::fs::read(p).unwrap();
    let wb = roe_parser::ooxml::xlsx::XlsxParser::parse(&bytes).unwrap();
    for (i, sh) in wb.sheets.iter().enumerate() {
        println!("sheet {} name={} pivot={}", i, sh.name, sh.pivot.is_some());
        if let Some(m) = &sh.pivot {
            println!("  field_filters = {:?}", m.field_filters);
        }
        for r in 0..6u32 {
            for c in 0..9u32 {
                let v = sh.cells.get(r, c);
                if !matches!(v, roe_model::calc::CellValue::Empty) {
                    println!("  ({},{}) = {:?}", r, c, v);
                }
            }
        }
    }
}
