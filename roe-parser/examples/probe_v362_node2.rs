fn show(tag: &str, wb: &roe_model::calc::Workbook, i: usize) {
    let p = wb.sheets[i].pivot.as_ref().unwrap();
    println!("  [{}] cols={:?} extra={} shown={:?} node_state={:?} last_col={}", tag, p.col_field_names, p.header_layers_extra, p.collapsed_col_fields, p.node_state, p.last_col);
}
fn shape(wb: &roe_model::calc::Workbook, i: usize) -> Vec<String> {
    let p = wb.sheets[i].pivot.as_ref().unwrap();
    let mut out = Vec::new();
    for y in p.col_tree.children.iter().filter(|c| !c.is_subtotal) {
        let qs: Vec<String> = y.children.iter().filter(|q| !q.is_subtotal).map(|q| format!("{}:{}", q.value, q.children.iter().filter(|m| !m.is_subtotal).count())).collect();
        out.push(format!("{}=>[{}]", y.value, qs.join(",")));
    }
    out
}
fn main() {
    let path = std::env::args().nth(1).expect("path");
    let bytes = std::fs::read(&path).expect("read");
    let doc = roe_parser::RoeDocument::open_xlsx_bytes(&bytes).expect("parse");
    let mut wb = match doc { roe_parser::RoeDocument::Calc(wb) => wb, _ => panic!("not calc") };
    let i = wb.sheets.iter().position(|s| s.pivot.is_some()).expect("no pivot");
    let _ = roe_polars_bridge::pivot_toggle_collapse_in_place(&mut wb, i, "Jahre", false);
    show("展开Jahre", &wb, i);
    println!("  形状: {:?}", shape(&wb, i));
    let r = roe_polars_bridge::pivot_toggle_collapse_node_in_place(&mut wb, i, &["2015".into(), "2".into()], false);
    println!("展开 2015/2 => {:?}", r.map(|_| "OK"));
    show("展开节点后", &wb, i);
    println!("  形状: {:?}", shape(&wb, i));
    let p = wb.sheets[i].pivot.as_ref().unwrap();
    let rp = vec!["1".to_string()];
    println!("  数据: 2015/2 前缀键={:?} 2015/1 前缀键={:?} 2016/1 前缀键={:?}",
        p.data.get(&rp, &["2015".into(), "2".into()], 0),
        p.data.get(&rp, &["2015".into(), "1".into()], 0),
        p.data.get(&rp, &["2016".into(), "1".into()], 0));
    let r = roe_polars_bridge::pivot_toggle_collapse_node_in_place(&mut wb, i, &["2015".into(), "2".into()], true);
    println!("收起 2015/2 => {:?}", r.map(|_| "OK"));
    show("收起节点后", &wb, i);
    println!("  形状: {:?}", shape(&wb, i));
}
