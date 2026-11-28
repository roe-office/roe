// v349: 富文本 run 颜色(sharedStrings <rPr><color rgb|theme/>)。
// tdf124820: B1 = 红 "Lorem ipsum" + 黑空格 + 主题蓝(accent1=5B9BD5) "dolor sit amet"
//            B2 = 主题蓝 "consectetur adipiscing" + 黑空格 + 无色(默认黑) "elit"
use roe_api::test_support::open_calc_for_test as open_calc;
use roe_core::tile_geometry::{col_x_px, row_y_px};

const SAMPLE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../test_samples/xlsx/sc_uicalc_data__tdf124820.xlsx");

/// 返回 (红像素数, 蓝像素数, 深色像素数),统计范围是 (row, col=1) 这一格
fn count(row: u32) -> (u32, u32, u32) {
    let wb = open_calc(SAMPLE).expect("open failed");
    let mut renderer = roe_api::test_support::new_renderer(&wb);
    renderer.sheet_idx = 0;
    let (vw, vh, x0, x1, y0, y1) = {
        let sheet = &wb.sheets[0];
        let cfg = &renderer.config;
        let vw = col_x_px(sheet, 20, cfg) as u32 + 1;
        let vh = row_y_px(sheet, 50, cfg) as u32 + 1;
        (vw, vh,
         col_x_px(sheet, 1, cfg) as u32 + 2, col_x_px(sheet, 2, cfg) as u32 - 2,
         row_y_px(sheet, row, cfg) as u32 + 2, row_y_px(sheet, row + 1, cfg) as u32 - 2)
    };
    let mut buf = vec![0u8; (vw as usize) * (vh as usize) * 4];
    assert!(renderer.render_viewport_into(0.0, 0.0, vw, vh, 100, 0.0, 0.0, &mut buf), "render failed");
    let (mut red, mut blue, mut dark) = (0, 0, 0);
    for y in y0..y1 {
        for x in x0..x1 {
            let i = ((y * vw + x) * 4) as usize;
            let (r, g, b) = (buf[i] as i32, buf[i + 1] as i32, buf[i + 2] as i32);
            if r > 200 && g < 90 && b < 90 { red += 1; }
            if b > 170 && r < 150 && g > 110 && b - r > 60 { blue += 1; }
            if r < 70 && g < 70 && b < 70 { dark += 1; }
        }
    }
    (red, blue, dark)
}

#[test]
fn b1_has_red_and_blue_runs() {
    let (red, blue, _) = count(0);
    assert!(red > 5, "B1 应有红色文字像素,实际红={} 蓝={}", red, blue);
    assert!(blue > 5, "B1 应有主题蓝文字像素,实际红={} 蓝={}", red, blue);
}

#[test]
fn b2_has_blue_and_auto_black_no_red() {
    let (red, blue, dark) = count(1);
    assert!(blue > 5, "B2 应有主题蓝文字像素,实际蓝={}", blue);
    assert!(dark > 5, "B2 末段 elit 无颜色,应为默认黑,实际深色={}", dark);
    assert_eq!(red, 0, "B2 不应有红色像素,实际 {}", red);
}
