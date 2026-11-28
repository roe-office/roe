// 透视图:创建/刷新/改字段、创建校验、改名与删 sheet 守卫
use roe_model::calc::{Sheet, Workbook};
use roe_script::calc_api::{register, with_workbook};
use std::collections::HashMap;

const PT: &str = "数据透视表1";
const CFG: &str = r#"`{"rows":["Region"],"cols":["Product"],"values":["Sales"],"agg":"sum","filters":{}}`"#;

fn data_wb() -> Workbook {
    let mut wb = Workbook {
        sheets: vec![Sheet { name: "Data".into(), ..Default::default() }],
        named_ranges: HashMap::new(),
        named_formulas: HashMap::new(),
        styles: roe_model::style::StyleRegistry::default(),
        formula_dialect_source: Default::default(),
    };
    let rows = [["Region","Product","Sales"],["East","Apple","100"],["East","Banana","50"],["West","Apple","70"],["West","Banana","30"]];
    let mut e = rhai::Engine::new();
    register(&mut e);
    let mut script = String::new();
    for (r, row) in rows.iter().enumerate() {
        for (c, v) in row.iter().enumerate() {
            script.push_str(&format!("set_cell(0, {r}, {c}, \"{v}\");\n"));
        }
    }
    let _ = with_workbook(&mut wb, || { e.eval::<()>(&script).unwrap(); });
    wb
}

fn run(wb: &mut Workbook, script: &str) -> Result<String, String> {
    let mut e = rhai::Engine::new();
    register(&mut e);
    let mut out: Result<String, String> = Err("未执行".into());
    let _ = with_workbook(wb, || {
        out = e.eval::<rhai::Dynamic>(script).map(|d| d.to_string()).map_err(|er| er.to_string());
    });
    out
}

fn chart_json(placeholder_sheet: u32, pivot: &str) -> String {
    format!(r#"`{{"kind":"Bar","x_labels":["_"],"series":[{{"name":"_","data":[0]}}],"width_pt":300,"height_pt":200,"source":{{"sheet":{placeholder_sheet},"r1":0,"c1":0,"r2":0,"c2":0,"pivot":"{pivot}"}}}}`"#)
}

const PLAIN: &str = r#"`{"kind":"Bar","x_labels":["_"],"series":[{"name":"_","data":[0]}],"width_pt":300,"height_pt":200}`"#;

/// 数据表 + 透视结果表(下标 1);不含图表
fn base() -> Workbook {
    let mut wb = data_wb();
    assert_eq!(run(&mut wb, &format!(r#"pivot_create(0, {CFG}, "{PT}")"#)).unwrap(), "ok:1");
    wb
}

fn add_chart(wb: &mut Workbook, placeholder: u32) {
    run(wb, &format!("insert_chart(0, 0, 5, {})", chart_json(placeholder, PT))).unwrap();
}

#[test]
fn create_refresh_then_set_config_updates_chart() {
    let mut wb = base();
    add_chart(&mut wb, 0);
    assert!(roe_core::chart_source::refresh_chart_sources(&mut wb, 0));
    let c = &wb.sheets[0].floating_charts[0];
    assert_eq!(c.x_labels, vec!["East", "West"]);
    assert_eq!(c.series.iter().map(|s| s.name.as_str()).collect::<Vec<_>>(), vec!["Apple", "Banana"]);
    assert_eq!(c.series[0].data, vec![100.0, 70.0]);
    assert_eq!(c.series[1].data, vec![50.0, 30.0]);

    let r = run(&mut wb, r#"pivot_set_config(1, `{"rows":["Product"],"cols":["Region"],"values":["Sales"],"filters":[]}`)"#).unwrap();
    assert_eq!(r, "ok");
    assert!(roe_core::chart_source::refresh_chart_sources(&mut wb, 0));
    let c = &wb.sheets[0].floating_charts[0];
    assert_eq!(c.x_labels, vec!["Apple", "Banana"]);
    assert_eq!(c.series.iter().map(|s| s.name.as_str()).collect::<Vec<_>>(), vec!["East", "West"]);
    assert_eq!(c.series[0].data, vec![100.0, 50.0]);
    assert_eq!(c.series[1].data, vec![70.0, 30.0]);
}

#[test]
fn insert_rejects_missing_or_non_pivot_target() {
    let mut wb = base();
    for bad in ["nope", "Data"] {
        let r = run(&mut wb, &format!("insert_chart(0, 0, 5, {})", chart_json(0, bad)));
        assert!(r.is_err(), "pivot={bad} 应被拒");
    }
    assert!(wb.sheets[0].floating_charts.is_empty());
}

#[test]
fn rename_rejected_when_pivot_chart_references_result_sheet() {
    let mut wb = base();
    add_chart(&mut wb, 0);
    let r = run(&mut wb, r#"rename_sheet(1, "数据透视表9")"#).unwrap();
    assert!(r.starts_with("err:"), "{r}");
    assert_eq!(wb.sheets[1].name, PT);
}

#[test]
fn rename_ok_when_only_plain_chart_exists() {
    let mut wb = base();
    run(&mut wb, &format!("insert_chart(0, 0, 5, {PLAIN})")).unwrap();
    let r = run(&mut wb, r#"rename_sheet(1, "数据透视表9")"#).unwrap();
    assert_eq!(r, "ok");
    assert_eq!(wb.sheets[1].name, "数据透视表9");
}

#[test]
fn remove_result_sheet_rejected_while_pivot_chart_references_it() {
    let mut wb = base();
    add_chart(&mut wb, 0);
    let r = run(&mut wb, "remove_sheet(1)").unwrap();
    assert!(r.starts_with("err:"), "{r}");
    assert_eq!(wb.sheets.len(), 2);
}

#[test]
fn remove_data_source_rejected() {
    let mut wb = base();
    add_chart(&mut wb, 0);
    let r = run(&mut wb, "remove_sheet(0)").unwrap();
    assert!(r.starts_with("err:"), "{r}");
}

/// 守卫:透视图的 sheet 占位值不算"图表数据源",指向无人引用的空 sheet 时该 sheet 可删
#[test]
fn remove_sheet_pointed_by_pivot_placeholder_is_allowed() {
    let mut wb = base();
    wb.sheets.push(Sheet { name: "Blank".into(), ..Default::default() }); // 下标 2
    add_chart(&mut wb, 2);
    let r = run(&mut wb, "remove_sheet(2)").unwrap();
    assert_eq!(r, "ok", "占位值不应阻止删除");
    assert_eq!(wb.sheets.len(), 2);
}

/// 守卫:删除下标更小的 sheet 时,透视图的占位值不被下调
#[test]
fn remove_sheet_does_not_shift_pivot_placeholder() {
    let mut wb = base();
    wb.sheets.push(Sheet { name: "B1".into(), ..Default::default() }); // 下标 2
    wb.sheets.push(Sheet { name: "B2".into(), ..Default::default() }); // 下标 3
    add_chart(&mut wb, 3);
    assert_eq!(run(&mut wb, "remove_sheet(2)").unwrap(), "ok");
    let src = wb.sheets[0].floating_charts[0].source.as_ref().unwrap();
    assert_eq!(src.sheet, 3, "pivot 源的占位值不应下调");
    assert_eq!(src.pivot.as_deref(), Some(PT));
}
