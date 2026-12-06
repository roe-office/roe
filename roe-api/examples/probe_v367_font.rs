use std::time::Instant;
use roe_api::test_support::open_calc_for_test as open_calc;
use roe_core::tile::CalcTileRenderer;

fn render(wb: &roe_model::calc::Workbook, si: usize, buf: &mut [u8]) -> f64 {
    let mut r = CalcTileRenderer::new(wb);
    r.sheet_idx = si;
    let t = Instant::now();
    let ok = r.render_viewport_into(0.0, 0.0, 3200, 1800, 200, 30.0, 18.0, buf);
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
            for mode in ["old", "shared", "small"] {
                std::env::set_var("ROE_CHART_FONTMODE", mode);
                let mut ts = Vec::new();
                for _ in 0..4 {
                    ts.push(render(&wb, si, &mut cur));
                }
                let diff = if mode == "old" {
                    base.copy_from_slice(&cur);
                    0
                } else {
                    base.iter().zip(cur.iter()).filter(|(a, b)| a != b).count()
                };
                let txt: Vec<String> = ts.iter().map(|t| format!("{:.0}ms", t)).collect();
                println!("sheet{si} 模式={mode:<6} 4次耗时: {}  与old不同字节数={diff}", txt.join(" "));
            }
        }
    }
}
