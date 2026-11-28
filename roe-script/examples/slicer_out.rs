use roe_model::calc::{Sheet, Workbook};
use roe_script::calc_api::{register, with_workbook};
use std::collections::HashMap;

fn run(wb: &mut Workbook, e: &rhai::Engine, script: &str) -> String {
    let mut out = String::new();
    with_workbook(wb, || { out = e.eval::<String>(script).unwrap(); });
    out
}

fn main() {
    let mut wb = Workbook {
        sheets: vec![Sheet { name: "Data".into(), ..Default::default() }],
        named_ranges: HashMap::new(),
        named_formulas: HashMap::new(),
        styles: roe_model::style::StyleRegistry::default(),
        formula_dialect_source: Default::default(),
    };
    let rows = [
        ["Region", "Product", "Sales"],
        ["East", "Apple", "100"],
        ["East", "Banana", "50"],
        ["West", "Apple", "70"],
        ["West", "Banana", "30"],
    ];
    let mut e = rhai::Engine::new();
    register(&mut e);
    let mut script = String::new();
    for (r, row) in rows.iter().enumerate() {
        for (c, v) in row.iter().enumerate() {
            script.push_str(&format!("set_cell(0, {r}, {c}, \"{v}\");\n"));
        }
    }
    with_workbook(&mut wb, || { e.eval::<()>(&script).unwrap(); });
    let cfg: roe_polars_bridge::PivotConfig = serde_json::from_str(
        r#"{"rows":["Region"],"cols":["Product"],"values":["Sales"],"agg":"sum","filters":{}}"#,
    ).unwrap();
    let idx = roe_polars_bridge::pivot_sheet_into_workbook_v2(&mut wb, 0, &cfg, "PT".into()).unwrap();
    println!("pivot sheet idx = {idx}");

    if std::env::var("NOSLICER").is_ok() {
        let s = run(&mut wb, &e, r#"pivot_set_filter(1, "Region", `["East"]`)"#);
        println!("NOSLICER: pivot_set_filter Region=East => {s}");
        let bytes = roe_parser::ooxml::xlsx_writer::XlsxWriter::write(&wb).expect("write");
        std::fs::write("/tmp/slicer_test/noslicer.xlsx", &bytes).unwrap();
        println!("written {} bytes -> /tmp/slicer_test/noslicer.xlsx", bytes.len());
        return;
    }
    let r1 = run(&mut wb, &e, r#"slicer_insert(1, "Region", 20.0, 20.0, 140.0, 200.0)"#);
    let r2 = run(&mut wb, &e, r#"slicer_insert(1, "Product", 180.0, 20.0, 140.0, 200.0)"#);
    println!("insert Region  => {r1}");
    println!("insert Product => {r2}");
    let id1: i64 = r1[3..].parse().unwrap();
    let s = run(&mut wb, &e, &format!(r#"slicer_set_selection(1, {id1}, `["East"]`)"#));
    println!("set_selection Region=East => {s}");
    println!("list => {}", run(&mut wb, &e, "slicer_list(1)"));

    let bytes = roe_parser::ooxml::xlsx_writer::XlsxWriter::write(&wb).expect("write");
    std::fs::write("/tmp/slicer_test/slicer_out.xlsx", &bytes).unwrap();
    println!("written {} bytes -> /tmp/slicer_test/slicer_out.xlsx", bytes.len());
}
