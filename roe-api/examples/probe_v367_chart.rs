use std::time::Instant;
use roe_api::test_support::open_calc_for_test as open_calc;
use roe_core::tile::CalcTileRenderer;

fn main() {
    let n = 3200usize * 1800 * 4;
    let mut buf = vec![0u8; n];
    let scrolls: [(f32, f32); 4] = [(0.0, 0.0), (0.0, 300.0), (0.0, 3000.0), (200.0, 1000.0)];
    for path in std::env::args().skip(1) {
        println!("=== {path}");
        let wb = open_calc(&path).expect("open failed");
        for si in 0..wb.sheets.len() {
            for (sx, sy) in scrolls.iter() {
                let mut ts = Vec::new();
                for _ in 0..5 {
                    let mut r = CalcTileRenderer::new(&wb);
                    r.sheet_idx = si;
                    let t = Instant::now();
                    let ok = r.render_viewport_into(*sx, *sy, 3200, 1800, 200, 30.0, 18.0, &mut buf);
                    let d = t.elapsed();
                    if !ok { println!("sheet{si} 渲染失败"); break; }
                    ts.push(format!("{:.1}ms", d.as_secs_f64() * 1000.0));
                }
                println!("sheet{si} scroll=({sx},{sy}) 5次耗时: {}", ts.join(" "));
            }
        }
    }
}
