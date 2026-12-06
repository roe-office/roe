use std::time::Instant;
use roe_api::test_support::open_calc_for_test as open_calc;
use roe_core::tile::CalcTileRenderer;

fn render(wb: &roe_model::calc::Workbook, sx: f32, sy: f32, buf: &mut [u8]) -> std::time::Duration {
    let mut r = CalcTileRenderer::new(wb);
    r.sheet_idx = 0;
    let t = Instant::now();
    let ok = r.render_viewport_into(sx, sy, 3200, 1800, 200, 30.0, 18.0, buf);
    let d = t.elapsed();
    assert!(ok, "render failed");
    d
}

fn main() {
    let path = std::env::args().nth(1).expect("需要 xlsx 路径");
    let wb = open_calc(&path).expect("open failed");
    let n = 3200usize * 1800 * 4;
    let mut a = vec![0u8; n];
    let mut b = vec![0u8; n];
    let scrolls: [(f32, f32); 12] = [
        (0.0, 0.0), (0.0, 5000.0), (300.0, 0.0), (300.0, 5000.0),
        (1000.0, 20000.0), (47.0, 333.0), (2000.0, 100000.0), (123.5, 7777.7),
        (60.0, 0.0), (150.0, 40.0), (500.0, 1.0), (5000.0, 0.0),
    ];
    let mut bad = 0;
    for (i, (sx, sy)) in scrolls.iter().enumerate() {
        std::env::remove_var("ROE_FREEZE_FULL");
        let t_new = render(&wb, *sx, *sy, &mut a);
        std::env::set_var("ROE_FREEZE_FULL", "1");
        let t_old = render(&wb, *sx, *sy, &mut b);
        std::env::remove_var("ROE_FREEZE_FULL");
        let diff = a.iter().zip(b.iter()).filter(|(x, y)| x != y).count();
        if diff != 0 { bad += 1; }
        println!("#{i} scroll=({sx},{sy}) 新={:?} 旧={:?} 不同字节数={diff}", t_new, t_old);
    }
    println!("== 结果: {} 组中有 {} 组不一致", scrolls.len(), bad);
}
