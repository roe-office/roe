use std::time::Instant;
use roe_api::test_support::open_calc_for_test as open_calc;

type Db = std::sync::Arc<resvg::usvg::fontdb::Database>;

fn parse_ms(svg: &str, db: &Db) -> f64 {
    let mut last = 0.0;
    for _ in 0..3 {
        let mut opt = resvg::usvg::Options::default();
        opt.fontdb = db.clone();
        let t = Instant::now();
        let _ = resvg::usvg::Tree::from_str(svg, &opt);
        last = t.elapsed().as_secs_f64() * 1000.0;
    }
    last
}

fn main() {
    let path = std::env::args().nth(1).expect("需要 xlsx 路径");
    let cjk = std::env::args().nth(2).expect("需要 Noto CJK 字体文件路径");
    let latin = std::env::args().nth(3).expect("需要西文字体文件路径");
    let wb = open_calc(&path).expect("open failed");

    let mut full = resvg::usvg::fontdb::Database::new();
    full.load_system_fonts();
    full.set_serif_family("Noto Sans CJK SC");
    let full: Db = std::sync::Arc::new(full);

    let mut small = resvg::usvg::fontdb::Database::new();
    let t = Instant::now();
    small.load_font_file(&cjk).expect("加载CJK失败");
    small.load_font_file(&latin).expect("加载西文失败");
    println!("小库加载耗时 {:.0}ms, 字体面数={}", t.elapsed().as_secs_f64() * 1000.0, small.len());
    small.set_serif_family("Noto Sans CJK SC");
    small.set_sans_serif_family("Noto Sans CJK SC");
    let small: Db = std::sync::Arc::new(small);

    let mut small_lat = resvg::usvg::fontdb::Database::new();
    small_lat.load_font_file(&latin).expect("加载西文失败");
    small_lat.load_font_file(&cjk).expect("加载CJK失败");
    let lat_name = small_lat.faces().next().map(|f| f.families[0].0.clone()).unwrap_or_default();
    let cjk_name = small_lat.faces().last().map(|f| f.families[0].0.clone()).unwrap_or_default();
    println!("西文族名={lat_name} CJK族名={cjk_name}");
    small_lat.set_serif_family(lat_name.clone());
    let small_lat: Db = std::sync::Arc::new(small_lat);

    for (i, sc) in wb.sheets[0].floating_stat_charts.iter().enumerate() {
        let Some(svg) = roe_core::stat_chart_render::stat_chart_to_svg(&sc.model, 1016, 576, 1.0) else { continue };
        let a = parse_ms(&svg, &full);
        let b = parse_ms(&svg, &small);
        let c = parse_ms(&svg, &small_lat);
        println!("图{i}  全系统库(serif=NotoCJK)={a:.0}ms  小库(只2个文件,serif=NotoCJK)={b:.0}ms  小库(serif=西文,中文回退)={c:.0}ms");
    }
}
