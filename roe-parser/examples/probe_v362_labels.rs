fn main() {
    let path = std::env::args().nth(1).expect("path");
    let bytes = std::fs::read(&path).expect("read");
    let doc = roe_parser::RoeDocument::open_xlsx_bytes(&bytes).expect("parse");
    let mut wb = match doc { roe_parser::RoeDocument::Calc(wb) => wb, _ => panic!("not calc") };
    let i = wb.sheets.iter().position(|s| s.pivot.is_some()).expect("no pivot");
    let r = roe_polars_bridge::pivot_toggle_collapse_in_place(&mut wb, i, "Jahre", false);
    println!("展开Jahre => {:?}", r.map(|_| "OK"));
    let p = wb.sheets[i].pivot.as_ref().unwrap();
    for y in p.col_tree.children.iter().filter(|c| !c.is_subtotal) {
        let qs: Vec<String> = y.children.iter().map(|q| format!("{}{}", q.value, if q.is_subtotal {"(小计)"} else {""})).collect();
        println!("年 {} -> 季度节点 {:?}", y.value, qs);
    }
    let (rows, _c) = roe_model::pivot_layout::pivot_leaf_paths(p);
    println!("行叶子前3: {:?}", rows.iter().take(3).collect::<Vec<_>>());
    println!("label_map: {:?}", p.group_item_labels);
}
