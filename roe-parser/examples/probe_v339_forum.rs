fn main() {
    let p = "test_samples/xlsx/sc_data_xlsx__forum-mso-de-104083.xlsx";
    let wb = roe_parser::ooxml::xlsx::XlsxParser::parse(&std::fs::read(p).unwrap()).unwrap();
    for (i, sh) in wb.sheets.iter().enumerate() {
        println!("sheet{} name={} pivot={}", i, sh.name, sh.pivot.is_some());
        if sh.pivot.is_some() {
            for r in 2..8u32 {
                let row: Vec<String> = (0..5u32).map(|c| format!("{:?}", sh.cells.get(r, c))).collect();
                println!("  r{}: {}", r, row.join(" | "));
            }
        }
    }
}
