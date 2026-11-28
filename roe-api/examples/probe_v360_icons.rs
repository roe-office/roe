use std::ffi::{CStr, CString};
fn icons(h: u64, i: u32, tag: &str) {
    let p = roe_api::roe_get_pivot_collapse_icons(h, i);
    let s = if p.is_null() { "NULL".to_string() } else { let s = unsafe { CStr::from_ptr(p) }.to_string_lossy().to_string(); roe_api::roe_free_string(p); s };
    let n_exp = s.matches("\"collapsed\":false").count();
    let n_col = s.matches("\"collapsed\":true").count();
    println!("[{}] 收起⊞={} 展开⊟={}\n    {}", tag, n_col, n_exp, s);
}
fn main() {
    let path = std::env::args().nth(1).expect("path");
    let bytes = std::fs::read(&path).expect("read");
    let h = roe_api::roe_open_document_from_bytes(bytes.as_ptr(), bytes.len(), 5);
    assert!(h != 0, "open failed");
    // 官方原件的透视表在 sheet 0
    let i = 0u32;
    icons(h, i, "载入");
    for (f, c) in [("Jahre", 0), ("Quartale", 0), ("Quartale", 1), ("Jahre", 1)] {
        let fc = CString::new(f).unwrap();
        let r = roe_api::roe_pivot_toggle_collapse(h, i, fc.as_ptr(), c);
        println!("toggle {} collapsed={} => {}", f, c, r);
        icons(h, i, &format!("{} {}", if c == 0 { "展开" } else { "收起" }, f));
    }
    roe_api::roe_close_document(h);
}
