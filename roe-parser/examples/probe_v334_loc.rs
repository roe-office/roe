use roe_parser::ooxml::xlsx::XlsxParser;
fn main() {
    let path = "test_samples/xlsx/sc_xlsx_pivot-table__PivotTableCellFormatsTest_1_DataFieldInRow_RowLabelColor.xlsx";
    let data = std::fs::read(path).unwrap();
    let wb = XlsxParser::parse(&data).unwrap();
    let sh = wb.sheets.iter().find(|s| s.name == "Sheet1").unwrap();
    if let Some(p) = sh.pivot.as_ref() {
        println!("base=({},{}) last=({},{}) data_row_start={} data_col_start={}",
            p.base_row, p.base_col, p.last_row, p.last_col, p.data_row_start, p.data_col_start);
    }
    if let Some(p) = sh.pivot.as_ref() { println!("cells_rect = {:?}", p.cells_rect); }
    println!("used_bounds = {:?}", sh.cells.used_bounds());
    for r in 0..8u32 {
        let mut line = String::new();
        for c in 0..11u32 {
            let v = format!("{:?}", sh.cells.get(r, c));
            let v: String = v.chars().take(14).collect();
            line.push_str(&format!("{:<15}", v));
        }
        println!("r{}: {}", r, line);
    }
}
