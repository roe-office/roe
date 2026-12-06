//! v369 Writer 卡顿探针:量打开、排版缓存、首屏渲染、重复渲染、滚动。
//! 用法: probe_v369_writer <docx路径> ; 可选环境变量 VH(视口高pt,默认800) SCALE(像素倍率,默认2.0)
use std::ffi::CStr;
use std::time::Instant;

fn take(p: *mut std::os::raw::c_char) -> String {
    if p.is_null() { return "NULL".into(); }
    let s = unsafe { CStr::from_ptr(p) }.to_string_lossy().to_string();
    roe_api::roe_free_string(p);
    s
}

fn render(h: u64, y: f32, w: f32, vh: f32, scale: f32, buf: &mut Vec<u8>) -> (i32, f64) {
    let pw = (w * scale).round() as u32;
    let ph = (vh * scale).round() as u32;
    let need = (pw * ph * 4) as usize;
    if buf.len() != need { *buf = vec![0u8; need]; }
    let t = Instant::now();
    let code = roe_api::roe_render_writer_viewport(h, 0.0, y, w, vh, pw, ph, buf.as_mut_ptr(), buf.len());
    (code, t.elapsed().as_secs_f64() * 1000.0)
}

fn stats(name: &str, v: &mut Vec<f64>) {
    if v.is_empty() { return; }
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let sum: f64 = v.iter().sum();
    println!("#S {} n={} min={:.1} med={:.1} avg={:.1} max={:.1} ms", name, v.len(), v[0], v[v.len() / 2], sum / v.len() as f64, v[v.len() - 1]);
}

fn main() {
    let path = std::env::args().nth(1).expect("path");
    let vh: f32 = std::env::var("VH").ok().and_then(|s| s.parse().ok()).unwrap_or(800.0);
    let scale: f32 = std::env::var("SCALE").ok().and_then(|s| s.parse().ok()).unwrap_or(2.0);
    let bytes = std::fs::read(&path).expect("read");
    println!("#0 file={} size={}KB VH={} SCALE={}", path, bytes.len() / 1024, vh, scale);

    let t = Instant::now();
    let h = roe_api::roe_open_document_from_bytes(bytes.as_ptr(), bytes.len(), 4);
    println!("#1 打开文档 {:.1} ms handle={}", t.elapsed().as_secs_f64() * 1000.0, h);
    if h == 0 { println!("open failed: {}", take(roe_api::roe_last_error_message())); return; }

    let t = Instant::now();
    let js = take(roe_api::roe_get_writer_document_size(h));
    println!("#2 首次取文档尺寸(含排版缓存构建) {:.1} ms", t.elapsed().as_secs_f64() * 1000.0);
    let v: serde_json::Value = serde_json::from_str(&js).unwrap_or_default();
    let w = v["width"].as_f64().unwrap_or(595.0) as f32;
    let total = v["canvas_height"].as_f64().unwrap_or(1000.0) as f32;
    let pages = v["pages"].as_array().map(|a| a.len()).unwrap_or(0);
    println!("#2b width={} height={} pages={}", w, total, pages);

    let mut buf: Vec<u8> = Vec::new();

    // 首屏第一次渲染
    let (c, ms) = render(h, 0.0, w, vh, scale, &mut buf);
    println!("#3 首屏第一次渲染 {:.1} ms code={}", ms, c);

    // A 同位置重复
    let mut a = Vec::new();
    for _ in 0..5 { let (_, ms) = render(h, 0.0, w, vh, scale, &mut buf); a.push(ms); }
    println!("#4 同位置重复5次: {:?}", a.iter().map(|x| format!("{:.1}", x)).collect::<Vec<_>>());
    stats("A 同位置重复", &mut a);

    // B 均匀跳转20个位置
    let span = (total - vh).max(1.0);
    let mut b = Vec::new();
    for i in 0..20 {
        let y = span * (i as f32) / 19.0;
        let (c, ms) = render(h, y, w, vh, scale, &mut buf);
        println!("#5 跳转 y={:.0} {:.1} ms code={}", y, ms, c);
        b.push(ms);
    }
    stats("B 均匀跳转", &mut b);

    // C 从中段连续小步滚动20步(模拟滚轮)
    let mut cc = Vec::new();
    let start = span * 0.5;
    for i in 0..20 {
        let y = start + 30.0 * i as f32;
        let (_, ms) = render(h, y, w, vh, scale, &mut buf);
        cc.push(ms);
    }
    println!("#6 小步滚动: {:?}", cc.iter().map(|x| format!("{:.1}", x)).collect::<Vec<_>>());
    stats("C 小步滚动", &mut cc);

    roe_api::roe_close_document(h);
}
