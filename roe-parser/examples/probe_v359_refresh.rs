fn main() {
    for path in std::env::args().skip(1) {
        let bytes = std::fs::read(&path).expect("read");
        let doc = roe_parser::RoeDocument::open_xlsx_bytes(&bytes).expect("parse");
        let mut wb = match doc { roe_parser::RoeDocument::Calc(wb) => wb, _ => panic!("not calc") };
        println!("##### {}", path);
        let idxs: Vec<usize> = wb.sheets.iter().enumerate().filter(|(_, s)| s.pivot.is_some()).map(|(i, _)| i).collect();
        for i in idxs {
            let p = wb.sheets[i].pivot.as_ref().unwrap();
            println!("sheet {} cols={:?} extra={}", i, p.col_field_names, p.header_layers_extra);
            let r = roe_polars_bridge::pivot_set_layout_in_place(&mut wb, i, roe_model::calc::PivotLayoutMode::Compact);
            println!("  set_layout(Compact) => {:?}", r.map(|_| "OK"));
            let r2 = roe_polars_bridge::refresh_pivot_in_place(&mut wb, i);
            println!("  refresh => {:?}", r2.map(|_| "OK"));
        }
    }
}
