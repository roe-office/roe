use roe_api::test_support::open_calc_for_test as open_calc;
use roe_core::tile_geometry::{col_x_px, row_y_px};

fn render(wb: &roe_model::calc::Workbook, i: usize, out: &str) {
    let evaluator = Box::new(roe_calc::CachedEvaluator::new(wb));
    let mut renderer = roe_core::tile::CalcTileRenderer::new(wb).with_formula_evaluator(evaluator);
    renderer.sheet_idx = i;
    let sheet = &wb.sheets[i];
    let cfg = &renderer.config;
    let vw = col_x_px(sheet, 20, cfg) as u32 + 1;
    let vh = row_y_px(sheet, 50, cfg) as u32 + 1;
    let mut buf = vec![0u8; (vw as usize) * (vh as usize) * 4];
    let ok = renderer.render_viewport_into(0.0, 0.0, vw, vh, 100, 0.0, 0.0, &mut buf);
    if ok {
        let pixmap = tiny_skia::Pixmap::from_vec(buf, tiny_skia::IntSize::from_wh(vw, vh).unwrap()).unwrap();
        std::fs::write(out, pixmap.encode_png().unwrap()).unwrap();
        println!("-> {} ({}x{})", out, vw, vh);
    } else {
        println!("render_viewport_into returned false: {}", out);
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let path = &args[1];
    let dir = args.get(2).map(|s| s.as_str()).unwrap_or("/tmp/out_v360_toggle");
    let _ = std::fs::create_dir_all(dir);
    let mut wb = open_calc(path).expect("open failed");
    let i = wb.sheets.iter().position(|s| s.pivot.is_some()).expect("no pivot");
    render(&wb, i, &format!("{}/t0_loaded.png", dir));
    let steps: [(&str, &str, bool); 3] = [
        ("t1_expand_Jahre", "Jahre", false),
        ("t2_expand_Quartale", "Quartale", false),
        ("t3_collapse_Jahre", "Jahre", true),
    ];
    for (name, f, c) in steps {
        let r = roe_polars_bridge::pivot_toggle_collapse_in_place(&mut wb, i, f, c);
        println!("toggle {} collapsed={} => {:?}", f, c, r.map(|_| "OK"));
        render(&wb, i, &format!("{}/{}.png", dir, name));
    }
}
