//! v369 Writer 样本筛选探针:单文件,输出一行 #R。
//! 列: 页数 文档高pt 打开ms 排版ms 首帧ms 最慢帧ms 文件KB 路径
use std::ffi::CStr;
use std::time::Instant;

fn take(p: *mut std::os::raw::c_char) -> String {
    if p.is_null() { return "NULL".into(); }
    let s = unsafe { CStr::from_ptr(p) }.to_string_lossy().to_string();
    roe_api::roe_free_string(p);
    s
}

fn main() {
    let path = std::env::args().nth(1).expect("path");
    let vh: f32 = 800.0;
    let scale: f32 = 2.0;
    let bytes = std::fs::read(&path).expect("read");
    let kb = bytes.len() / 1024;

    let t = Instant::now();
    let h = roe_api::roe_open_document_from_bytes(bytes.as_ptr(), bytes.len(), 4);
    let open_ms = t.elapsed().as_secs_f64() * 1000.0;
    if h == 0 { println!("#R FAIL_OPEN {} {}", kb, path); return; }

    let t = Instant::now();
    let js = take(roe_api::roe_get_writer_document_size(h));
    let layout_ms = t.elapsed().as_secs_f64() * 1000.0;
    if js == "NULL" { println!("#R FAIL_LAYOUT {} {}", kb, path); return; }
    let v: serde_json::Value = serde_json::from_str(&js).unwrap_or_default();
    let w = v["width"].as_f64().unwrap_or(595.0) as f32;
    let total = v["height"].as_f64().unwrap_or(1000.0) as f32;
    let pages = v["pages"].as_array().map(|a| a.len()).unwrap_or(0);

    let pw = (w * scale).round() as u32;
    let ph = (vh * scale).round() as u32;
    let mut buf = vec![0u8; (pw * ph * 4) as usize];
    let span = (total - vh).max(0.0);
    let mut first = 0.0f64;
    let mut worst = 0.0f64;
    for (i, frac) in [0.0f32, 0.25, 0.5, 0.75, 1.0].iter().enumerate() {
        let y = span * frac;
        let t = Instant::now();
        let code = roe_api::roe_render_writer_viewport(h, 0.0, y, w, vh, pw, ph, buf.as_mut_ptr(), buf.len());
        let ms = t.elapsed().as_secs_f64() * 1000.0;
        if code != 0 { println!("#R FAIL_RENDER code={} {} {}", code, kb, path); return; }
        if i == 0 { first = ms; }
        if ms > worst { worst = ms; }
    }
    println!("#R {} {:.0} {:.1} {:.1} {:.1} {:.1} {} {}", pages, total, open_ms, layout_ms, first, worst, kb, path);
    roe_api::roe_close_document(h);
}
