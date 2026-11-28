// v346: containsText 等规则要搜的文字在 cfRule 的 text 属性里,
// 不能拿公式 NOT(ISERROR(SEARCH(..))) 当文字去比。
use roe_api::test_support::open_calc_for_test as open_calc;

fn conds(name: &str) -> Vec<String> {
    let path = format!("{}/../test_samples/xlsx/{}.xlsx", env!("CARGO_MANIFEST_DIR"), name);
    let wb = open_calc(&path).expect("open failed");
    wb.sheets[0].cond_formats.iter().filter_map(|r| match &r.kind {
        roe_model::calc::ConditionalFormatKind::CellFormat { condition, .. } => Some(condition.clone()),
        _ => None,
    }).collect()
}

#[test]
fn contains_text_uses_text_attribute() {
    assert_eq!(conds("sc_data_xlsx__cond_parent"), vec!["text_contains:test".to_string()]);
    let mut c = conds("sc_data_xlsx__tdf41722");
    c.sort();
    assert_eq!(c, vec!["text_contains:a".to_string(), "text_contains:b".to_string(), "text_contains:c".to_string()]);
}
