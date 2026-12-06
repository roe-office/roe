use roe_api::test_support::open_calc_for_test as open_calc;

type Db = std::sync::Arc<resvg::usvg::fontdb::Database>;

fn render(svg: &str, db: &Db, w: u32, h: u32) -> Vec<u8> {
    let mut opt = resvg::usvg::Options::default();
    opt.fontdb = db.clone();
    let tree = resvg::usvg::Tree::from_str(svg, &opt).expect("parse");
    let mut pm = resvg::tiny_skia::Pixmap::new(w, h).unwrap();
    resvg::render(&tree, resvg::tiny_skia::Transform::identity(), &mut pm.as_mut());
    pm.data().to_vec()
}

fn main() {
    let path = std::env::args().nth(1).expect("xlsx");
    let wb = open_calc(&path).expect("open");
    let mut a = resvg::usvg::fontdb::Database::new();
    a.load_system_fonts();
    a.set_serif_family("Noto Sans CJK SC");
    let a: Db = std::sync::Arc::new(a);
    let mut b = resvg::usvg::fontdb::Database::new();
    b.load_system_fonts();
    b.set_serif_family("DejaVu Sans");
    let b: Db = std::sync::Arc::new(b);
    for (i, sc) in wb.sheets[0].floating_stat_charts.iter().enumerate() {
        let Some(svg) = roe_core::stat_chart_render::stat_chart_to_svg(&sc.model, 1016, 576, 1.0) else { continue };
        let pa = render(&svg, &a, 1016, 576);
        let pb = render(&svg, &b, 1016, 576);
        let diff = pa.chunks(4).zip(pb.chunks(4)).filter(|(x, y)| x != y).count();
        println!("图{i} 不同像素数={diff} / {}", 1016 * 576);
        let _ = image_dump(i, &pa, &pb);
    }
}

fn image_dump(i: usize, a: &[u8], b: &[u8]) -> std::io::Result<()> {
    for (tag, d) in [("cur", a), ("dejavu", b)] {
        let mut pm = resvg::tiny_skia::Pixmap::new(1016, 576).unwrap();
        pm.data_mut().copy_from_slice(d);
        let _ = pm.save_png(format!("/tmp/v367_chart{i}_{tag}.png"));
    }
    Ok(())
}
