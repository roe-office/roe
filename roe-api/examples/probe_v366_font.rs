use std::time::Instant;
use roe_api::test_support::open_calc_for_test as open_calc;
use roe_core::tile::CalcTileRenderer;

fn main() {
    let path = std::env::args().nth(1).expect("需要 xlsx 路径");
    let wb = open_calc(&path).expect("open failed");
    let (vw, vh) = (3200u32, 1800u32); // 1600x900 逻辑窗口, zoom 200%
    let mut buf = vec![0u8; (vw as usize) * (vh as usize) * 4];
    let scrolls = [0.0f32, 5000.0, 20000.0, 0.0, 5000.0];

    println!("== A. 每帧新建 renderer(现状)");
    for (i, sy) in scrolls.iter().enumerate() {
        let t0 = Instant::now();
        let mut r = CalcTileRenderer::new(&wb);
        let t_new = t0.elapsed();
        r.sheet_idx = 0;
        let t1 = Instant::now();
        let ok = r.render_viewport_into(0.0, *sy, vw, vh, 200, 30.0, 18.0, &mut buf);
        println!("  #{i} new()={:?}  render={:?}  ok={ok}", t_new, t1.elapsed());
    }

    println!("== B. 复用字体资源(new_with_fonts/take_fonts)");
    let mut fonts = None;
    for (i, sy) in scrolls.iter().enumerate() {
        let t0 = Instant::now();
        let mut r = match fonts.take() {
            Some((f, l, s)) => CalcTileRenderer::new_with_fonts(&wb, f, l, s),
            None => CalcTileRenderer::new(&wb),
        };
        let t_new = t0.elapsed();
        r.sheet_idx = 0;
        let t1 = Instant::now();
        let ok = r.render_viewport_into(0.0, *sy, vw, vh, 200, 30.0, 18.0, &mut buf);
        println!("  #{i} new/复用={:?}  render={:?}  ok={ok}", t_new, t1.elapsed());
        fonts = Some(r.take_fonts());
    }
}
