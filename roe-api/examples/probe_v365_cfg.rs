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
    assert!(h != 0, "open failed");
    let s = take(roe_api::roe_get_pivot_config(h, 0));
    println!("P365 config: {}", &s[..s.len().min(400)]);
    if s == "NULL" { println!("P365 last_error: {}", take(roe_api::roe_last_error_message())); }
}
