use roe_parser::ooxml::xlsx::XlsxParser;
fn main() {
    let path = "test_samples/xlsx/sc_xlsx_pivot-table__PivotTableCellFormatsTest_1_DataFieldInRow_RowLabelColor.xlsx";
    let wb = XlsxParser::parse(&std::fs::read(path).unwrap()).unwrap();
    let sh = wb.sheets.iter().find(|s| s.name == "Sheet1").unwrap();
    let p = sh.pivot.as_ref().unwrap();
    println!("rows={:?} cols={:?} vals={:?}", p.row_field_names, p.col_field_names, p.value_fields.iter().map(|v| v.name.clone()).collect::<Vec<_>>());
    println!("data_on_rows={} data_row_start={} data_col_start={} last=({},{}) cells_rect={:?}", p.data_on_rows, p.data_row_start, p.data_col_start, p.last_row, p.last_col, p.cells_rect);
    for r in 3..9u32 {
        let mut line = String::new();
        for c in 6..13u32 {
            let v: String = format!("{:?}", sh.cells.get(r, c)).chars().take(13).collect();
            line.push_str(&format!("{:<14}", v));
        }
        println!("r{}: {}", r, line);
    }
}
