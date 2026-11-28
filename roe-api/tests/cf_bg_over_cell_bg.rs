// v346: 条件格式(cellIs/notBetween)命中时,红底不能被单元格自己的底色盖住。
// 样本 tdf167019:F4/F6 的值为 0,不在 32~100 之间,应为红底(#CC0000);
// D4 的值 117 在 100~152 之间,不命中,不能是红底。
use roe_api::test_support::open_calc_for_test as open_calc;
use roe_core::tile_geometry::{col_x_px, row_y_px};

fn pixel(buf: &[u8], vw: u32, x: u32, y: u32) -> (u8, u8, u8) {
    let i = ((y * vw + x) * 4) as usize;
    (buf[i], buf[i + 1], buf[i + 2])
}
fn is_red(p: (u8, u8, u8)) -> bool { p.0 > 180 && p.1 < 40 && p.2 < 40 }

#[test]
fn cf_red_bg_not_covered_by_cell_bg() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../test_samples/xlsx/sc_data_xlsx__tdf167019.xlsx");
    let wb = open_calc(path).expect("open failed");
    let mut renderer = roe_core::tile::CalcTileRenderer::new(&wb);
    renderer.sheet_idx = 0;
    let sheet = &wb.sheets[0];
    let cfg = &renderer.config;
    let vw = col_x_px(sheet, 20, cfg) as u32 + 1;
    let vh = row_y_px(sheet, 50, cfg) as u32 + 1;
    // (行,列)从0开始: F4=(3,5) F6=(5,5) D4=(3,3)
    let at = |r: u32, c: u32| (col_x_px(sheet, c, cfg) as u32 + 5, row_y_px(sheet, r, cfg) as u32 + 5);
    let (f4x, f4y) = at(3, 5);
    let (f6x, f6y) = at(5, 5);
    let (d4x, d4y) = at(3, 3);
    let mut buf = vec![0u8; (vw as usize) * (vh as usize) * 4];
    let ok = renderer.render_viewport_into(0.0, 0.0, vw, vh, 100, 0.0, 0.0, &mut buf);
    assert!(ok, "render failed");
    let p_f4 = pixel(&buf, vw, f4x, f4y);
    let p_f6 = pixel(&buf, vw, f6x, f6y);
    let p_d4 = pixel(&buf, vw, d4x, d4y);
    assert!(is_red(p_f4), "F4 应为红底,实际 RGB={:?}", p_f4);
    assert!(is_red(p_f6), "F6 应为红底,实际 RGB={:?}", p_f6);
    assert!(!is_red(p_d4), "D4 不应为红底,实际 RGB={:?}", p_d4);
}
