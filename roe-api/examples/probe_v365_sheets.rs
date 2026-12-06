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
    if h == 0 { println!("P365s open failed"); return; }
    for i in 0..5u32 {
        let s = take(roe_api::roe_get_pivot_config(h, i));
        if s == "NULL" {
            let e = take(roe_api::roe_last_error_message());
            println!("P365s sheet{} 无PivotMeta/失败: {}", i, e.chars().take(110).collect::<String>());
        } else {
            let v: serde_json::Value = serde_json::from_str(&s).unwrap_or_default();
            println!("P365s sheet{} OK rows={} cols={} values={}", i, v["rows"], v["cols"], v["values"]);
        }
    }
}
