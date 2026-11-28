// v346: duplicateValues/uniqueValues 条件格式需要看同范围其他单元格。
// 样本 invalid_ext_data_validation:C1:C9 全是 "xxx"(全部重复) -> 应套橙粉底;B 列无规则 -> 白底。
use roe_api::test_support::open_calc_for_test as open_calc;
use roe_core::tile_geometry::{col_x_px, row_y_px};

fn pixel(buf: &[u8], vw: u32, x: u32, y: u32) -> (u8, u8, u8) {
    let i = ((y * vw + x) * 4) as usize;
    (buf[i], buf[i + 1], buf[i + 2])
}
fn is_white(p: (u8, u8, u8)) -> bool { p.0 > 240 && p.1 > 240 && p.2 > 240 }

#[test]
fn duplicate_values_fill_applied() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../test_samples/xlsx/sc_data_xlsx__invalid_ext_data_validation.xlsx");
    let wb = open_calc(path).expect("open failed");
    let mut renderer = roe_core::tile::CalcTileRenderer::new(&wb);
    renderer.sheet_idx = 0;
    let sheet = &wb.sheets[0];
    let cfg = &renderer.config;
    let vw = col_x_px(sheet, 20, cfg) as u32 + 1;
    let vh = row_y_px(sheet, 50, cfg) as u32 + 1;
    let at = |r: u32, c: u32| (col_x_px(sheet, c, cfg) as u32 + 4, row_y_px(sheet, r, cfg) as u32 + 4);
    let (cx, cy) = at(0, 2); // C1
    let (c9x, c9y) = at(8, 2); // C9
    let (bx, by) = at(0, 1); // B1
    let mut buf = vec![0u8; (vw as usize) * (vh as usize) * 4];
    assert!(renderer.render_viewport_into(0.0, 0.0, vw, vh, 100, 0.0, 0.0, &mut buf), "render failed");
    let p_c1 = pixel(&buf, vw, cx, cy);
    let p_c9 = pixel(&buf, vw, c9x, c9y);
    let p_b1 = pixel(&buf, vw, bx, by);
    assert!(!is_white(p_c1) && p_c1.0 > p_c1.2, "C1 应为橙粉底,实际 RGB={:?}", p_c1);
    assert!(!is_white(p_c9) && p_c9.0 > p_c9.2, "C9 应为橙粉底,实际 RGB={:?}", p_c9);
    assert!(is_white(p_b1), "B1 应为白底,实际 RGB={:?}", p_b1);
}
