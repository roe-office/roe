fn main() {
    let path = std::env::args().nth(1).expect("path");
    let bytes = std::fs::read(&path).expect("read");
    let doc = roe_parser::RoeDocument::open_xlsx_bytes(&bytes).expect("parse");
    let mut wb = match doc { roe_parser::RoeDocument::Calc(wb) => wb, _ => panic!("not calc") };
    let i = wb.sheets.iter().position(|s| s.pivot.is_some()).expect("no pivot");
    let _ = roe_polars_bridge::pivot_toggle_collapse_in_place(&mut wb, i, "Jahre", false);
    let r = roe_polars_bridge::pivot_toggle_collapse_node_in_place(&mut wb, i, &["2015".into(), "2".into()], false);
    println!("展开 2015/2 => {:?}", r.map(|_| "OK"));
    let p = wb.sheets[i].pivot.as_ref().unwrap();
    let months: Vec<String> = p.col_tree.children[0].children.iter().find(|q| q.value == "2").map(|q| q.children.iter().filter(|m| !m.is_subtotal).map(|m| m.value.clone()).collect()).unwrap_or_default();
    println!("2015/2 的月份节点: {:?}", months);
    for kw in ["1", "2", "3", "4", "5"] {
        let rp = vec![kw.to_string()];
        let q2 = p.data.get(&rp, &["2015".into(), "2".into()], 0);
        let q1 = p.data.get(&rp, &["2015".into(), "1".into()], 0);
        let q3 = p.data.get(&rp, &["2015".into(), "3".into()], 0);
        let msum: f64 = months.iter().filter_map(|m| p.data.get(&rp, &["2015".into(), "2".into(), m.clone()], 0)).sum();
        println!("  KW行{}: 2015/1={:?} 2015/2={:?} 2015/3={:?} 2015/2月份之和={}", kw, q1, q2, q3, msum);
    }
}
