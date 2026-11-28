fn main() {
    let p = "test_samples/xlsx/sc_xlsx_pivot-table__shared-dategroup.xlsx";
    let wb = roe_parser::ooxml::xlsx::XlsxParser::parse(&std::fs::read(p).unwrap()).unwrap();
    for (i, sh) in wb.sheets.iter().enumerate() {
        println!("sheet{} name={} pivot={}", i, sh.name, sh.pivot.is_some());
        if sh.pivot.is_some() {
            for (r, c) in [(2u32, 0u32), (3, 0), (2, 5), (3, 5)] {
                println!("  cell({},{}) = {:?}", r, c, sh.cells.get(r, c));
            }
        }
    }
}
