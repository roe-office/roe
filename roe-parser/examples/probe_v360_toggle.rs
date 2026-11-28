fn show(tag: &str, wb: &roe_model::calc::Workbook, i: usize) {
    let p = wb.sheets[i].pivot.as_ref().unwrap();
    println!("  [{}] cols={:?} extra={} shown_collapsed={:?} full={:?} collapsed_fields={:?} last_row={} last_col={}", tag, p.col_field_names, p.header_layers_extra, p.collapsed_col_fields, p.col_fields_full, p.collapsed_fields, p.last_row, p.last_col);
}
fn main() {
    let path = std::env::args().nth(1).expect("path");
    let bytes = std::fs::read(&path).expect("read");
    let doc = roe_parser::RoeDocument::open_xlsx_bytes(&bytes).expect("parse");
    let mut wb = match doc { roe_parser::RoeDocument::Calc(wb) => wb, _ => panic!("not calc") };
    let i = wb.sheets.iter().position(|s| s.pivot.is_some()).expect("no pivot");
    show("载入", &wb, i);
    for (f, c) in [("Jahre", false), ("Quartale", false), ("Quartale", true), ("Jahre", true), ("不存在", true)] {
        let r = roe_polars_bridge::pivot_toggle_collapse_in_place(&mut wb, i, f, c);
        println!("toggle {} collapsed={} => {:?}", f, c, r.map(|_| "OK"));
        show("之后", &wb, i);
    }
}
