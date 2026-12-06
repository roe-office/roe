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
    let path = std::env::args().nth(1).expect("需要 xlsx 路径");
    let mut wb = open_calc(&path).expect("open failed");
    let mut buf = vec![0u8; 3200usize * 1800 * 4];
    println!("=== {path}  sheets={}", wb.sheets.len());
    for si in 0..wb.sheets.len() {
        println!("sheet{si} name={} 是透视表={}", wb.sheets[si].name, wb.sheets[si].pivot.is_some());
    }
    for si in 0..wb.sheets.len() {
        let r0 = render(&wb, si, &mut buf);
        let r1 = render(&wb, si, &mut buf);
        println!("sheet{si} 刷新前渲染: {:.0}ms {:.0}ms", r0, r1);
    }
    for si in 0..wb.sheets.len() {
        if wb.sheets[si].pivot.is_none() { continue; }
        for i in 0..4 {
            let t = Instant::now();
            let res = roe_polars_bridge::refresh_pivot_in_place(&mut wb, si);
            let ms = t.elapsed().as_secs_f64() * 1000.0;
            println!("sheet{si} refresh_pivot_in_place #{i}: {:.0}ms 结果={:?}", ms, res.is_ok());
            if let Err(e) = res { println!("  错误: {e}"); break; }
        }
    }
    for si in 0..wb.sheets.len() {
        let r0 = render(&wb, si, &mut buf);
        let r1 = render(&wb, si, &mut buf);
        println!("sheet{si} 刷新后渲染: {:.0}ms {:.0}ms", r0, r1);
    }
}
