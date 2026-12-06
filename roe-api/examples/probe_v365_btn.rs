use std::ffi::CStr;
fn take(p: *mut std::os::raw::c_char) -> String {
    if p.is_null() { return "NULL".into(); }
    let s = unsafe { CStr::from_ptr(p) }.to_string_lossy().to_string();
    roe_api::roe_free_string(p);
    s
}
fn main() {
    let path = std::env::args().nth(1).expect("path");
    let bytes = std::fs::read(&path).expect("read");
    let h = roe_api::roe_open_document_from_bytes(bytes.as_ptr(), bytes.len(), 5);
    if h == 0 { println!("P365b open failed"); return; }
    for i in 0..4u32 {
        let c = take(roe_api::roe_get_pivot_config(h, i));
        if c == "NULL" { println!("P365b sheet{} 无PivotMeta", i); continue; }
        let v: serde_json::Value = serde_json::from_str(&c).unwrap_or_default();
        println!("P365b sheet{} meta rows={} cols={} layout={}", i, v["rows"], v["cols"], v["layout"]);
        let e = take(roe_api::roe_get_pivot_extent(h, i));
        println!("P365b sheet{} extent={}", i, e);
        let b = take(roe_api::roe_get_pivot_buttons(h, i));
        println!("P365b sheet{} buttons={}", i, b.chars().take(600).collect::<String>());
    }
}
