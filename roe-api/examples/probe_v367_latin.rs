use std::time::Instant;
use roe_api::test_support::open_calc_for_test as open_calc;

fn one(sc: &roe_model::calc::FloatingStatChart) -> (f64, Vec<u8>) {
    let t = Instant::now();
    let v = roe_core::stat_chart_render::render_stat_chart_to_rgba(&sc.model, 1016, 576, 1.0).expect("render");
    (t.elapsed().as_secs_f64() * 1000.0, v)
}

fn main() {
    let wb = open_calc(&std::env::args().nth(1).expect("xlsx")).expect("open");
    let _ = one(&wb.sheets[0].floating_stat_charts[0]); // 预热字体库
    for (i, sc) in wb.sheets[0].floating_stat_charts.iter().enumerate() {
        std::env::set_var("ROE_CHART_NO_LATIN", "1");
        let (t_old, old) = one(sc);
        std::env::remove_var("ROE_CHART_NO_LATIN");
        let (t_new, new) = one(sc);
        let diff = old.chunks(4).zip(new.chunks(4)).filter(|(a, b)| a != b).count();
        println!("图{i} 旧={t_old:.0}ms 新={t_new:.0}ms 不同像素数={diff}");
        for (tag, d) in [("old", &old), ("new", &new)] {
            let mut pm = resvg::tiny_skia::Pixmap::new(1016, 576).unwrap();
            pm.data_mut().copy_from_slice(d);
            let _ = pm.save_png(format!("/tmp/v367_lat{i}_{tag}.png"));
        }
    }
}
