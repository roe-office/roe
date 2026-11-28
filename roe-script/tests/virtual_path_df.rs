//! v355:df_load_csv / df_load_file 认工作区虚拟路径(经 MediaAssetSource)。
use roe_model::calc::{Sheet, Workbook};
use roe_script::calc_df_api::DatasetStore;
use roe_script::engine::ScriptEngine;
use roe_script::media_context::MediaAssetSource;

struct Fake;
impl MediaAssetSource for Fake {
    fn read_media(&self, p: &str) -> Result<Vec<u8>, String> {
        match p {
            "/inputs/t.csv" => Ok("订单号,金额\n00123,10\nORD2,20\n".as_bytes().to_vec()),
            _ => Err(format!("not found: {p}")),
        }
    }
}

fn wb() -> Workbook {
    Workbook {
        sheets: vec![Sheet { name: "Sheet1".into(), ..Default::default() }],
        named_ranges: Default::default(),
        named_formulas: Default::default(),
        styles: roe_model::style::StyleRegistry::default(),
        formula_dialect_source: Default::default(),
    }
}

fn run(script: &str, src: Option<&dyn MediaAssetSource>) -> String {
    let eng = ScriptEngine::new();
    let mut w = wb();
    let mut ds = DatasetStore::new();
    let (_, ret) = eng.run_calc_ds_media(script, &mut w, &mut ds, src).expect("script ok");
    ret.as_str().map(|s| s.to_string()).unwrap_or_else(|| ret.to_string())
}

#[test]
fn virtual_csv_loads_when_source_bound() {
    let r = run(r#"df_load_csv("/inputs/t.csv", ",", true)"#, Some(&Fake));
    assert!(r.contains("ok"), "got: {r}");
}

#[test]
fn virtual_csv_keeps_leading_zero_text() {
    let r = run(r#"df_load_csv("/inputs/t.csv", ",", true); df_info()"#, Some(&Fake));
    assert!(r.contains("订单号"), "got: {r}");
}

#[test]
fn virtual_path_errors_without_source() {
    let r = run(r#"df_load_csv("/inputs/t.csv", ",", true)"#, None);
    assert!(r.contains("err:"), "got: {r}");
}

#[test]
fn virtual_path_missing_file_reports_error() {
    let r = run(r#"df_load_csv("/inputs/nope.csv", ",", true)"#, Some(&Fake));
    assert!(r.contains("err:") && r.contains("nope.csv"), "got: {r}");
}
