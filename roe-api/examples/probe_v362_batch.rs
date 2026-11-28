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
    if renderer.render_viewport_into(0.0, 0.0, vw, vh, 100, 0.0, 0.0, &mut buf) {
        if let Some(sz) = tiny_skia::IntSize::from_wh(vw, vh) {
            if let Some(pm) = tiny_skia::Pixmap::from_vec(buf, sz) {
                let _ = std::fs::write(out, pm.encode_png().unwrap());
            }
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let src = &args[1];
    let dir = &args[2];
    let _ = std::fs::create_dir_all(dir);
    let mut names: Vec<_> = std::fs::read_dir(src).unwrap().filter_map(|e| e.ok()).map(|e| e.path())
        .filter(|p| p.extension().map_or(false, |x| x == "xlsx")).collect();
    names.sort();
    for p in names {
        let stem = p.file_stem().unwrap().to_string_lossy().to_string();
        let ps = p.to_string_lossy().to_string();
        let r = std::panic::catch_unwind(|| {
            let mut wb = match open_calc(&ps) { Ok(w) => w, Err(_) => return 0usize };
            let idxs: Vec<usize> = wb.sheets.iter().enumerate().filter(|(_, s)| s.pivot.is_some()).map(|(i, _)| i).collect();
            for &i in &idxs {
                render(&wb, i, &format!("{}/{}__s{}_load.png", dir, stem, i));
                let rr = roe_polars_bridge::refresh_pivot_in_place(&mut wb, i);
                if rr.is_ok() {
                    render(&wb, i, &format!("{}/{}__s{}_refresh.png", dir, stem, i));
                } else {
                    std::fs::write(format!("{}/{}__s{}_refresh.err", dir, stem, i), format!("{:?}", rr.err())).ok();
                }
            }
            idxs.len()
        });
        match r { Ok(n) if n > 0 => println!("OK {} ({} pivot)", stem, n), Ok(_) => {}, Err(_) => println!("PANIC {}", stem) }
    }
}
