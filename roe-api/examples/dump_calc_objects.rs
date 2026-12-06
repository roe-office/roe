use std::ffi::{CStr, CString};
fn main() {
    let path = std::env::args().nth(1).expect("用法: dump_calc_objects <file.xlsx>");
    let bytes = std::fs::read(&path).unwrap();
    let h = roe_api::roe_open_document_from_bytes(bytes.as_ptr(), bytes.len(), 5);
    println!("handle={h}");
    let p = roe_api::roe_calc_list_objects(h, 0);
    if p.is_null() { println!("list_objects = null"); return; }
    let s = unsafe { CStr::from_ptr(p) }.to_string_lossy().to_string();
    println!("{s}");
    let _ = CString::new("");
}
