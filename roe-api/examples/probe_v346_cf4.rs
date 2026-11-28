use roe_api::test_support::open_calc_for_test as open_calc;
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let wb = open_calc(&args[1]).expect("open failed");
    let sh = &wb.sheets[0];
    println!("P346D 规则总数={}", sh.cond_formats.len());
    for (i, r) in sh.cond_formats.iter().enumerate() {
        let desc = match &r.kind {
            roe_model::calc::ConditionalFormatKind::CellFormat { condition, format } =>
                format!("CellFormat cond={:?} bg={:?}", condition, format.bg_color),
            _ => "其他类型".to_string(),
        };
        println!("P346D 规则{} range={:?}-{:?} {}", i, r.range.start, r.range.end, desc);
    }
}
