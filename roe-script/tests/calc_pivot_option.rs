// pivot_set_option:repeat_labels 开关
use roe_model::calc::{Sheet, Workbook};
use roe_script::calc_api::{register, with_workbook};
use std::collections::HashMap;

const CFG: &str = r#"`{"rows":["Region","Product"],"cols":[],"values":["Sales"],"agg":"sum","filters":{}}`"#;

fn wb() -> Workbook {
    let mut wb = Workbook {
        sheets: vec![Sheet { name: "Data".into(), ..Default::default() }],
        named_ranges: HashMap::new(),
        named_formulas: HashMap::new(),
        styles: roe_model::style::StyleRegistry::default(),
        formula_dialect_source: Default::default(),
    };
    let rows = [["Region","Product","Sales"],["East","Apple","100"],["East","Banana","50"],["West","Apple","70"]];
    let mut e = rhai::Engine::new();
    register(&mut e);
    let mut script = String::new();
    for (r, row) in rows.iter().enumerate() {
        for (c, v) in row.iter().enumerate() {
            script.push_str(&format!("set_cell(0, {r}, {c}, \"{v}\");\n"));
        }
    }
    let _ = with_workbook(&mut wb, || { e.eval::<()>(&script).unwrap(); });
    let mut e = rhai::Engine::new();
    register(&mut e);
    let _ = with_workbook(&mut wb, || { e.eval::<String>(&format!(r#"pivot_create(0, {CFG}, "PT")"#)).unwrap(); });
    wb
}

fn run(wb: &mut Workbook, script: &str) -> String {
    let mut e = rhai::Engine::new();
    register(&mut e);
    let mut out = String::new();
    let _ = with_workbook(wb, || { out = e.eval::<String>(script).unwrap(); });
    out
}

fn rl(wb: &mut Workbook) -> bool {
    let j = run(wb, "get_pivot_config(1)");
    serde_json::from_str::<serde_json::Value>(&j).unwrap()["repeat_labels"].as_bool().unwrap()
}

#[test]
fn set_repeat_labels_on_off() {
    let mut w = wb();
    assert!(!rl(&mut w));
    assert_eq!(run(&mut w, r#"pivot_set_option(1, "repeat_labels", "true")"#), "ok");
    assert!(rl(&mut w));
    assert_eq!(run(&mut w, r#"pivot_set_option(1, "repeat_labels", "false")"#), "ok");
    assert!(!rl(&mut w));
}

#[test]
fn rejects_unknown_key_bad_value_and_non_pivot_sheet() {
    let mut w = wb();
    let r = run(&mut w, r#"pivot_set_option(1, "nope", "true")"#);
    assert!(r.starts_with("err:") && r.contains("repeat_labels"), "{r}");
    let r = run(&mut w, r#"pivot_set_option(1, "repeat_labels", "yes")"#);
    assert!(r.starts_with("err:"), "{r}");
    let r = run(&mut w, r#"pivot_set_option(0, "repeat_labels", "true")"#);
    assert!(r.starts_with("err:"), "{r}");
    assert!(!rl(&mut w), "失败不应改动状态");
}
