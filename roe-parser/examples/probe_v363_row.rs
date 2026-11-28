fn dump(wb: &roe_model::calc::Workbook, i: usize, tag: &str) -> usize {
    let p = wb.sheets[i].pivot.as_ref().unwrap();
    let (rows, cols) = roe_model::pivot_layout::pivot_leaf_paths(p);
    let empty: Vec<String> = Vec::new();
    let c0: &Vec<String> = cols.first().unwrap_or(&empty);
    println!("[{}] 行叶子={} last_row={} last_col={} node_state={:?}", tag, rows.len(), p.last_row, p.last_col, p.node_state);
    for r in rows.iter().take(14) {
        println!("    {:?}  首列叶={:?}  行总计={:?}", r, p.data.get(r, c0, 0), p.data.get(r, &empty, 0));
    }
    rows.len()
}
fn main() {
    let path = std::env::args().nth(1).expect("path");
    let bytes = std::fs::read(&path).expect("read");
    let doc = roe_parser::RoeDocument::open_xlsx_bytes(&bytes).expect("parse");
    let mut wb = match doc { roe_parser::RoeDocument::Calc(wb) => wb, _ => panic!("not calc") };
    let i = wb.sheets.iter().position(|s| s.pivot.is_some()).expect("no pivot");
    let (nrow, ncol) = { let p = wb.sheets[i].pivot.as_ref().unwrap(); (p.row_field_names.len(), p.col_field_names.len()) };
    println!("行字段数={} 列字段数={}", nrow, ncol);
    let n0 = dump(&wb, i, "载入");
    let (rows, cols) = { let p = wb.sheets[i].pivot.as_ref().unwrap(); roe_model::pivot_layout::pivot_leaf_paths(p) };
    let p1: Vec<String> = rows[0][..1].to_vec();
    println!("== 收起 {:?} => {:?}", p1, roe_polars_bridge::pivot_toggle_collapse_row_node_in_place(&mut wb, i, &p1, true).map(|_| "OK"));
    let n1 = dump(&wb, i, "收起外层");
    println!("== 展开 {:?} => {:?}", p1, roe_polars_bridge::pivot_toggle_collapse_row_node_in_place(&mut wb, i, &p1, false).map(|_| "OK"));
    let n2 = dump(&wb, i, "展开回来");
    println!("行叶子数: 载入={} 收起={} 展开回={} (载入应==展开回)", n0, n1, n2);
    if nrow >= 3 {
        let p2: Vec<String> = rows.iter().find(|r| r.len() == 2).expect("无长度2路径")[..2].to_vec();
        println!("== 收起中间层 {:?} => {:?}", p2, roe_polars_bridge::pivot_toggle_collapse_row_node_in_place(&mut wb, i, &p2, true).map(|_| "OK"));
        dump(&wb, i, "收起中间层");
        let _ = roe_polars_bridge::pivot_toggle_collapse_row_node_in_place(&mut wb, i, &p2, false);
    }
    let bad0: Vec<String> = vec![];
    let bad1: Vec<String> = rows[0].clone();
    println!("空路径 => {:?}", roe_polars_bridge::pivot_toggle_collapse_row_node_in_place(&mut wb, i, &bad0, true).map(|_| "OK"));
    println!("满长路径 => {:?}", roe_polars_bridge::pivot_toggle_collapse_row_node_in_place(&mut wb, i, &bad1, true).map(|_| "OK"));
    dump(&wb, i, "无效路径后");
    if ncol >= 2 {
        let cp: Vec<String> = cols[0][..1].to_vec();
        let _ = roe_polars_bridge::pivot_toggle_collapse_row_node_in_place(&mut wb, i, &p1, true);
        println!("== 行{:?}+列{:?} 同时收起 => {:?}", p1, cp, roe_polars_bridge::pivot_toggle_collapse_node_in_place(&mut wb, i, &cp, true).map(|_| "OK"));
        let p = wb.sheets[i].pivot.as_ref().unwrap();
        println!("交叉格(行前缀,列前缀)={:?}", p.data.get(&p1, &cp, 0));
        dump(&wb, i, "行列同收起");
    }
}
