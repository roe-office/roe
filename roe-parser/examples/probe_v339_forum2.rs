fn main() {
    let p = "test_samples/xlsx/sc_data_xlsx__forum-mso-de-104083.xlsx";
    let bytes = std::fs::read(p).unwrap();
    let wb = match roe_parser::RoeDocument::open_xlsx_bytes(&bytes).unwrap() {
        roe_parser::RoeDocument::Calc(wb) => wb, _ => panic!() };
    for (i, sh) in wb.sheets.iter().enumerate() {
        println!("sheet{} name={} pivot={}", i, sh.name, sh.pivot.is_some());
        if i == 0 {
            for r in 2..8u32 {
                let row: Vec<String> = (0..5u32).map(|c| format!("{:?}", sh.cells.get(r, c))).collect();
                println!("  r{}: {}", r, row.join(" | "));
            }
        }
    }
}
