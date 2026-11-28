fn main() {
    let p = "test_samples/xlsx/sc_data_xlsx__tdf167689_xmlMaps_and_xmlColumnPr.xlsx";
    let doc = roe_parser::RoeDocument::open_xlsx_file(p).expect("parse");
    if let roe_parser::RoeDocument::Calc(wb) = doc {
        for (&col, column) in wb.sheets[0].cells.cols.iter() {
            for b in &column.blocks {
                for (i, v) in b.values.iter().enumerate() {
                    println!("r{} c{}: {:?}", b.start_row + i as u32, col, v);
                }
            }
        }
    }
}
