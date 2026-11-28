use roe_parser::ooxml::xlsx::XlsxParser;
fn main() {
    let path = "test_samples/xlsx/sc_xlsx_pivot-table__PivotTableCellFormatsTest_1_DataFieldInRow_RowLabelColor.xlsx";
    let wb = XlsxParser::parse(&std::fs::read(path).unwrap()).unwrap();
    let sh = wb.sheets.iter().find(|s| s.name == "Sheet1").unwrap();
    let p = sh.pivot.as_ref().unwrap();
    for (i, c) in p.col_tree.children.iter().enumerate() {
        println!("col_child[{}] value={:?} is_subtotal={} cached_span={} children={}", i, c.value, c.is_subtotal, c.cached_span, c.children.len());
    }
    println!("hide_col_subtotals={} hide_row_subtotals={}", p.hide_col_subtotals, p.hide_row_subtotals);
    for r in 4..7u32 {
        println!("r{} L={:?} M={:?}", r, sh.cells.get(r, 11), sh.cells.get(r, 12));
    }
}
