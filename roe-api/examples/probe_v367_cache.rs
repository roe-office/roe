use std::time::Instant;
use roe_api::test_support::open_calc_for_test as open_calc;
use roe_core::tile::CalcTileRenderer;

fn render(wb: &roe_model::calc::Workbook, si: usize, sx: f32, sy: f32, buf: &mut [u8]) -> f64 {
    let mut r = CalcTileRenderer::new(wb);
    r.sheet_idx = si;
    let t = Instant::now();
    let ok = r.render_viewport_into(sx, sy, 3200, 1800, 200, 30.0, 18.0, buf);
    let d = t.elapsed().as_secs_f64() * 1000.0;
    assert!(ok, "render failed");
    d
}

fn main() {
    let n = 3200usize * 1800 * 4;
    for path in std::env::args().skip(1) {
        println!("=== {path}");
        let wb = open_calc(&path).expect("open failed");
        for si in 0..wb.sheets.len() {
            let mut base = vec![0u8; n];
            let mut cur = vec![0u8; n];
            for (sx, sy) in [(0.0f32, 0.0f32), (0.0, 300.0), (200.0, 1000.0), (47.5, 333.3)] {
                std::env::set_var("ROE_NO_CHART_CACHE", "1");
                let t_off = render(&wb, si, sx, sy, &mut base);
                std::env::remove_var("ROE_NO_CHART_CACHE");
                let mut ts = Vec::new();
                let mut bad = 0;
                for _ in 0..3 {
                    ts.push(render(&wb, si, sx, sy, &mut cur));
                    bad += base.iter().zip(cur.iter()).filter(|(a, b)| a != b).count();
                }
                let txt: Vec<String> = ts.iter().map(|t| format!("{:.0}ms", t)).collect();
                println!("sheet{si} scroll=({sx},{sy}) 无缓存={:.0}ms 有缓存3次={}  与无缓存不同字节数={bad}", t_off, txt.join(" "));
            }
        }
    }
}
