use roe_api::test_support::open_calc_for_test as open_calc;
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let wb = open_calc(&args[1]).expect("open failed");
    for (si, sh) in wb.sheets.iter().enumerate() {
        println!("P346B sheet{} {} 规则数={}", si, sh.name, sh.cond_formats.len());
        for (i, r) in sh.cond_formats.iter().take(6).enumerate() {
            let k = match &r.kind {
                roe_model::calc::ConditionalFormatKind::CellFormat { condition, format } =>
                    format!("CellFormat cond={} bg={:?} fg={:?}", condition, format.bg_color, format.fg_color),
                roe_model::calc::ConditionalFormatKind::DataBar { .. } => "DataBar".to_string(),
                roe_model::calc::ConditionalFormatKind::ColorScale { .. } => "ColorScale".to_string(),
                roe_model::calc::ConditionalFormatKind::IconSet { .. } => "IconSet".to_string(),
                #[allow(unreachable_patterns)]
                _ => "其他".to_string(),
            };
            println!("P346B   规则{} range={:?}-{:?} {}", i, r.range.start, r.range.end, k);
        }
    }
}
