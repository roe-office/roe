use std::io::Read;
fn main() {
    let base = concat!(env!("CARGO_MANIFEST_DIR"), "/../test_samples/xlsx/sc_xlsx_pivot-table__PivotTableCellFormatsTest_");
    for nm in [
        "5_DataFieldInColumnAndTwoRowFields_DataColor",
        "6_SingleDataFieldInColumn_DataColor",
        "7_TwoRowTwoColumnFields_DataColor",
    ] {
        let path = format!("{}{}.xlsx", base, nm);
        let data = std::fs::read(&path).expect("read");
        // 文件里的原始声明
        let mut z = zip::ZipArchive::new(std::io::Cursor::new(data.clone())).unwrap();
        let mut xml = String::new();
        z.by_name("xl/pivotTables/pivotTable1.xml").unwrap().read_to_string(&mut xml).unwrap();
        let raw = roe_parser::ooxml::pivot::parse_pivot_layout(&xml);
        println!("===== {}", nm);
        println!("parse_pivot_layout(原始) = {:?}", raw);
        let wb = roe_parser::ooxml::xlsx::XlsxParser::parse(&data).expect("parse");
        let sh = wb.sheets.iter().find(|s| s.name == "Sheet1").unwrap();
        let pv = sh.pivot.as_ref().unwrap();
        println!("meta.layout_mode = {:?}", pv.layout_mode);
        println!("subtotals_bottom={} hide_row_sub={} hide_col_sub={} data_on_rows={}",
            pv.subtotals_bottom, pv.hide_row_subtotals, pv.hide_col_subtotals, pv.data_on_rows);
    }
}
