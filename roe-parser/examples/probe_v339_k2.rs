fn main() {
    let p = "test_samples/xlsx/sc_xlsx_pivot-table__shared-dategroup.xlsx";
    let wb = roe_parser::ooxml::xlsx::XlsxParser::parse(&std::fs::read(p).unwrap()).unwrap();
    let sh = wb.sheets.iter().find(|s| s.pivot.is_some()).unwrap();
    for r in 2..10u32 {
        let mut line = String::new();
        for c in [0u32, 1, 2, 3, 5, 6, 7, 8] {
            line.push_str(&format!("{:?} | ", sh.cells.get(r, c)));
        }
        println!("r{}: {}", r, line);
    }
    let pv = sh.pivot.as_ref().unwrap();
    println!("pivot meta: {:?}", format!("{:?}", pv).chars().take(300).collect::<String>());
}
