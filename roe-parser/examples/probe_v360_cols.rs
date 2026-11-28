fn show(tag: &str, i: usize, p: &roe_model::calc::PivotMeta) {
    println!("  [{}] sheet {} cols={:?} extra={} collapsed_col_fields={:?}", tag, i, p.col_field_names, p.header_layers_extra, p.collapsed_col_fields);
    println!("  [{}]   col_fields_full={:?} collapsed_fields={:?}", tag, p.col_fields_full, p.collapsed_fields);
    println!("  [{}]   derived_cols={:?} last_row={} last_col={}", tag, p.derived_cols.iter().map(|d| format!("{}:{}", d.name, d.group_by)).collect::<Vec<_>>(), p.last_row, p.last_col);
}
fn main() {
    for path in std::env::args().skip(1) {
        let bytes = std::fs::read(&path).expect("read");
        let doc = roe_parser::RoeDocument::open_xlsx_bytes(&bytes).expect("parse");
        let mut wb = match doc { roe_parser::RoeDocument::Calc(wb) => wb, _ => panic!("not calc") };
        println!("##### {}", path);
        let idxs: Vec<usize> = wb.sheets.iter().enumerate().filter(|(_, s)| s.pivot.is_some()).map(|(i, _)| i).collect();
        for i in idxs {
            show("载入", i, wb.sheets[i].pivot.as_ref().unwrap());
            let r = roe_polars_bridge::refresh_pivot_in_place(&mut wb, i);
            println!("  refresh => {:?}", r.map(|_| "OK"));
            show("刷新后", i, wb.sheets[i].pivot.as_ref().unwrap());
        }
    }
}
