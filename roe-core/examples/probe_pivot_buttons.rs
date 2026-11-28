// 目测用:透视图字段按钮叠加层。用法: cargo run -p roe-core --example probe_pivot_buttons -- <输出目录>
use roe_core::chart_pivot_buttons::{chart_model_to_svg_with_pivot_buttons, PivotButtons};
use roe_core::chart_render::svg_to_pixmap;
use roe_model::impress::ChartModel;
use serde_json::json;

fn main() {
    let dir = std::env::args().nth(1).expect("用法: probe_pivot_buttons <输出目录>");
    std::fs::create_dir_all(&dir).unwrap();
    let labels: Vec<String> = (1..=12).map(|i| format!("KW {:02}", i)).collect();
    let d = |k: f64| -> Vec<f64> { (0..12).map(|i| 50000.0 + ((i as f64 * 37.0 + k * 11.0) % 23.0) * 9000.0).collect() };
    let series = json!([
        {"name": "2015", "data": d(1.0)},
        {"name": "2016", "data": d(2.0)},
        {"name": "2017", "data": d(3.0)}
    ]);
    let golden = PivotButtons {
        filters: vec![],
        values: vec!["Summe".into()],
        axis: vec!["KW".into()],
        legend: vec!["Jahre".into(), "Quartale".into(), "Datum".into()],
    };
    let cjk = PivotButtons {
        filters: vec!["地区".into()],
        values: vec!["销售金额".into()],
        axis: vec!["周次".into()],
        legend: vec!["年".into(), "季度".into()],
    };
    let cases: Vec<(&str, &str, &PivotButtons)> = vec![
        ("golden_right", "Right", &golden),
        ("cjk_right", "Right", &cjk),
        ("golden_top", "Top", &golden),
        ("golden_bottom", "Bottom", &golden),
        ("golden_left", "Left", &golden),
    ];
    let (w, h) = (900u32, 450u32);
    for (name, pos, b) in cases {
        let m = json!({"kind": "Bar", "x_labels": labels, "series": series, "show_legend": true, "legend_pos": pos});
        let model: ChartModel = serde_json::from_value(m).unwrap();
        let Some((svg, hits)) = chart_model_to_svg_with_pivot_buttons(&model, w, h, b) else {
            println!("{name}: None");
            continue;
        };
        std::fs::write(format!("{dir}/{name}.svg"), &svg).unwrap();
        match svg_to_pixmap(&svg, w, h) {
            Some(pm) => {
                let img = image::RgbaImage::from_raw(w, h, pm.data().to_vec()).unwrap();
                img.save(format!("{dir}/{name}.png")).unwrap();
            }
            None => println!("{name}: pixmap 失败"),
        }
        println!("{name}: {} 个按钮", hits.len());
        for x in &hits {
            println!("   {} {:?} x={:.0} y={:.0} w={:.0} h={:.0}", x.zone.as_str(), x.label, x.x, x.y, x.w, x.h);
        }
    }
    println!("done -> {dir}");
}
