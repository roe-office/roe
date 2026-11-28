fn show(tag: &str, wb: &roe_model::calc::Workbook, i: usize) {
    let p = wb.sheets[i].pivot.as_ref().unwrap();
    println!("  [{}] cols={:?} extra={} shown_collapsed={:?} full={:?} collapsed_fields={:?} node_state={:?} last_row={} last_col={}",
        tag, p.col_field_names, p.header_layers_extra, p.collapsed_col_fields, p.col_fields_full, p.collapsed_fields, p.node_state, p.last_row, p.last_col);
}
fn year_labels(wb: &roe_model::calc::Workbook, i: usize) -> Vec<(String, usize)> {
    let p = wb.sheets[i].pivot.as_ref().unwrap();
    p.col_tree.children.iter().filter(|c| !c.is_subtotal).map(|c| (c.value.clone(), c.children.iter().filter(|x| !x.is_subtotal).count())).collect()
}
fn main() {
    let path = std::env::args().nth(1).expect("path");
    let bytes = std::fs::read(&path).expect("read");
    let doc = roe_parser::RoeDocument::open_xlsx_bytes(&bytes).expect("parse");
    let mut wb = match doc { roe_parser::RoeDocument::Calc(wb) => wb, _ => panic!("not calc") };
    let i = wb.sheets.iter().position(|s| s.pivot.is_some()).expect("no pivot");
    show("载入", &wb, i);
    println!("  年->季度数: {:?}", year_labels(&wb, i));

    let r = roe_polars_bridge::pivot_toggle_collapse_in_place(&mut wb, i, "Jahre", false);
    println!("展开 Jahre => {:?}", r.map(|_| "OK"));
    show("展开Jahre后", &wb, i);
    println!("  年->季度数: {:?}", year_labels(&wb, i));
    let lc_jahre = wb.sheets[i].pivot.as_ref().unwrap().last_col;

    let years: Vec<String> = wb.sheets[i].pivot.as_ref().unwrap().col_tree.children.iter().filter(|c| !c.is_subtotal).map(|c| c.value.clone()).collect();
    println!("  年份: {:?}", years);
    let y0 = years[0].clone();
    let r = roe_polars_bridge::pivot_toggle_collapse_node_in_place(&mut wb, i, &[y0.clone()], false);
    println!("展开节点 {} 的 Quartale => {:?}", y0, r.map(|_| "OK"));
    show("展开单节点后", &wb, i);
    println!("  年->季度数: {:?}", year_labels(&wb, i));
    let lc_one = wb.sheets[i].pivot.as_ref().unwrap().last_col;
    println!("  last_col: 仅展开Jahre={} 再展开{}={}", lc_jahre, y0, lc_one);

    // 数据一致性:收起节点的"列前缀键"值 = 其子节点之和(取第一个行叶子)
    let p = wb.sheets[i].pivot.as_ref().unwrap();
    let (rows, _cols) = roe_model::pivot_layout::pivot_leaf_paths(p);
    let rp = rows.get(0).cloned().unwrap_or_default();
    println!("  行叶子样例: {:?}", rp);
    for y in years.iter().skip(1) {
        let v = p.data.get(&rp, &[y.clone()], 0);
        println!("  收起年 {} 的数据(行样例) = {:?}", y, v);
    }

    // 无效路径
    let before = wb.sheets[i].pivot.as_ref().unwrap().node_state.clone();
    let r = roe_polars_bridge::pivot_toggle_collapse_node_in_place(&mut wb, i, &[], false);
    println!("空路径 => {:?}", r.map(|_| "OK"));
    let r = roe_polars_bridge::pivot_toggle_collapse_node_in_place(&mut wb, i, &[y0.clone(), "x".into(), "y".into()], false);
    println!("过长路径 => {:?}", r.map(|_| "OK"));
    let after = wb.sheets[i].pivot.as_ref().unwrap().node_state.clone();
    println!("  node_state 不变: {}", before == after);

    // 回到收起
    let r = roe_polars_bridge::pivot_toggle_collapse_node_in_place(&mut wb, i, &[y0.clone()], true);
    println!("收起节点 {} => {:?}", y0, r.map(|_| "OK"));
    show("收起单节点后", &wb, i);
    let r = roe_polars_bridge::pivot_toggle_collapse_in_place(&mut wb, i, "Jahre", true);
    println!("收起 Jahre => {:?}", r.map(|_| "OK"));
    show("最终", &wb, i);
}
