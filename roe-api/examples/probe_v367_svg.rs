use std::time::Instant;
use roe_api::test_support::open_calc_for_test as open_calc;

type Db = std::sync::Arc<resvg::usvg::fontdb::Database>;

fn parse_ms(svg: &str, db: &Db) -> f64 {
    let mut last = 0.0;
    for _ in 0..2 {
        let mut opt = resvg::usvg::Options::default();
        opt.fontdb = db.clone();
        let t = Instant::now();
        let _ = resvg::usvg::Tree::from_str(svg, &opt);
        last = t.elapsed().as_secs_f64() * 1000.0;
    }
    last
}

fn drop_text_if(svg: &str, pred: &dyn Fn(&str) -> bool) -> String {
    let mut out = String::new();
    let mut rest = svg;
    while let Some(i) = rest.find("<text") {
        out.push_str(&rest[..i]);
        match rest[i..].find("</text>") {
            Some(j) => {
                let seg = &rest[i..i + j + 7];
                if !pred(seg) { out.push_str(seg); }
                rest = &rest[i + j + 7..];
            }
            None => { rest = ""; break; }
        }
    }
    out.push_str(rest);
    out
}

fn main() {
    let path = std::env::args().nth(1).expect("需要 xlsx 路径");
    let wb = open_calc(&path).expect("open failed");
    let mut d = resvg::usvg::fontdb::Database::new();
    d.load_system_fonts();
    d.set_serif_family("Noto Sans CJK SC");
    let db: Db = std::sync::Arc::new(d);
    let fams_s = std::env::var("ROE_FAMS").unwrap_or("DejaVu Sans,Liberation Sans,Noto Sans".to_string());
    let mut fams: Vec<String> = Vec::new();
    for f in fams_s.split(',') {
        let f = f.trim().to_string();
        let found = db.faces().any(|fi| fi.families.iter().any(|(n, _)| *n == f));
        println!("字体 [{f}] 系统中存在={found}");
        if found { fams.push(f); }
    }
    let non_ascii = |s: &str| !s.is_ascii();
    for (i, sc) in wb.sheets[0].floating_stat_charts.iter().enumerate() {
        let Some(svg) = roe_core::stat_chart_render::stat_chart_to_svg(&sc.model, 1016, 576, 1.0) else { continue };
        let texts = svg.matches("<text").count();
        let cjk = svg.matches("<text").count() - drop_text_if(&svg, &non_ascii).matches("<text").count();
        let a = parse_ms(&svg, &db);
        let d_ascii = parse_ms(&drop_text_if(&svg, &non_ascii), &db);
        println!("图{i} text数={texts} 含非ASCII的={cjk}  A原样={a:.0}ms  D只留ASCII(仍用NotoCJK)={d_ascii:.0}ms");
        for f in &fams {
            let s2 = svg.replace("font-family=\"serif\"", &format!("font-family=\"{f}\""));
            let all = parse_ms(&s2, &db);
            let asc = parse_ms(&drop_text_if(&s2, &non_ascii), &db);
            println!("    换成[{f}]: 全部文字={all:.0}ms  只留ASCII={asc:.0}ms");
        }
    }
}
