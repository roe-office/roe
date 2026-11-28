use std::ffi::{CStr, CString};
fn icons(h: u64, i: u32, tag: &str) {
    let p = roe_api::roe_get_pivot_collapse_icons(h, i);
    let s = if p.is_null() { "NULL".to_string() } else { let s = unsafe { CStr::from_ptr(p) }.to_string_lossy().to_string(); roe_api::roe_free_string(p); s };
    let v: serde_json::Value = serde_json::from_str(&s).unwrap_or(serde_json::Value::Null);
    let arr = v.as_array().cloned().unwrap_or_default();
    let n_col = arr.iter().filter(|x| x["collapsed"] == true).count();
    let n_exp = arr.len() - n_col;
    println!("[{}] 收起⊞={} 展开⊟={}", tag, n_col, n_exp);
    for x in &arr {
        let p = x["path"].to_string();
        if p.contains("2015") || tag.contains("展开Jahre") == false && false { println!("    {} {} row={} col={}", if x["collapsed"]==true {"⊞"} else {"⊟"}, p, x["row"], x["col"]); }
    }
    let q2016: Vec<String> = arr.iter().filter(|x| x["path"].to_string().starts_with("[\"2016\"")).map(|x| format!("{}{}", if x["collapsed"]==true {"⊞"} else {"⊟"}, x["path"])).collect();
    println!("    2016 相关: {:?}", q2016);
    let max_len = arr.iter().map(|x| x["path"].as_array().map(|a| a.len()).unwrap_or(0)).max().unwrap_or(0);
    println!("    最深图标路径长度={} (应<=2, Datum层无图标)", max_len);
}
fn main() {
    let path = std::env::args().nth(1).expect("path");
    let bytes = std::fs::read(&path).expect("read");
    let h = roe_api::roe_open_document_from_bytes(bytes.as_ptr(), bytes.len(), 5);
    assert!(h != 0, "open failed");
    let i = 0u32;
    icons(h, i, "载入");
    let f = CString::new("Jahre").unwrap();
    println!("展开Jahre => {}", roe_api::roe_pivot_toggle_collapse(h, i, f.as_ptr(), 0));
    icons(h, i, "展开Jahre");
    let pj = CString::new("[\"2015\",\"2\"]").unwrap();
    println!("展开节点2015/2 => {}", roe_api::roe_pivot_toggle_collapse_node(h, i, pj.as_ptr(), 0));
    icons(h, i, "展开2015/2");
    let bad = CString::new("[]").unwrap();
    println!("空路径 => {}", roe_api::roe_pivot_toggle_collapse_node(h, i, bad.as_ptr(), 0));
    println!("收起节点2015/2 => {}", roe_api::roe_pivot_toggle_collapse_node(h, i, pj.as_ptr(), 1));
    icons(h, i, "收起2015/2");
    roe_api::roe_close_document(h);
}
