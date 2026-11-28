fn main() {
    let n = "sc_xlsx_pivot-table__shared-group-field";
    let bytes = std::fs::read(format!("test_samples/xlsx/{n}.xlsx")).unwrap();
    for i in 0..12 {
        let wb = roe_parser::ooxml::xlsx::XlsxParser::parse(&bytes).unwrap();
        let has = wb.sheets.iter().any(|s| s.pivot.is_some());
        println!("run {i}: pivot_present={has} sheets={}", wb.sheets.len());
    }
}
