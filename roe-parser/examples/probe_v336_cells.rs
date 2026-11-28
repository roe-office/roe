fn main() {
    let p = concat!(env!("CARGO_MANIFEST_DIR"), "/../test_samples/xlsx/sc_xlsx_pivot-table__PivotTableCellFormatsTest_6_SingleDataFieldInColumn_DataColor.xlsx");
    let wb = roe_parser::ooxml::xlsx::XlsxParser::parse(&std::fs::read(p).unwrap()).unwrap();
    let sh = wb.sheets.iter().find(|s| s.name == "Sheet1").unwrap();
    for r in 3..16u32 {
        let t = |c: u32| match sh.cells.get(r, c) { roe_model::calc::CellValue::Text(t) => t.to_string(), roe_model::calc::CellValue::Number(n) => n.to_string(), _ => "·".into() };
        println!("行{:>2}: {} | {} | {} | {}", r + 1, t(6), t(7), t(8), t(9));
    }
}
