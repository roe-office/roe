// v349: top10 / aboveAverage 条件格式。样本 new_cond_format_test_export。
// 列: B top5 / D bottom5 / F top10% / H bottom15% / J 高于均值 / L 低于均值 / N 高于等于均值 / P 低于等于均值
// 数据行 1..21(0 起行号,表头在 row0);B~L 值 1..21,N、P 值 2..22。
use roe_api::test_support::open_calc_for_test as open_calc;
use roe_core::tile_render_helpers::cond_matches_ctx;
use roe_model::calc::ConditionalFormatKind;

const SAMPLE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../test_samples/xlsx/sc_data_xlsx__new_cond_format_test_export.xlsx");

fn cond_of(wb: &roe_model::calc::Workbook, col: u32) -> String {
    wb.sheets[0].cond_formats.iter().find_map(|r| match &r.kind {
        ConditionalFormatKind::CellFormat { condition, .. } if r.range.start.1 == col => Some(condition.clone()),
        _ => None,
    }).unwrap_or_default()
}

/// 返回该列 row 1..=21 每格是否命中
fn hits(col: u32) -> Vec<bool> {
    let wb = open_calc(SAMPLE).expect("open failed");
    let sh = &wb.sheets[0];
    let cond = cond_of(&wb, col);
    (1..=21u32).map(|row| {
        let v = sh.cells.get(row, col);
        cond_matches_ctx(&v, &cond, Some(sh), Some(&wb), None, Some((row, col)), Some((1, col)))
    }).collect()
}

fn idx(h: &[bool]) -> Vec<usize> { h.iter().enumerate().filter(|(_, b)| **b).map(|(i, _)| i + 1).collect() }

#[test]
fn parsed_condition_strings() {
    let wb = open_calc(SAMPLE).expect("open failed");
    assert_eq!(cond_of(&wb, 1), "top10:5:top:n");
    assert_eq!(cond_of(&wb, 3), "top10:5:bottom:n");
    assert_eq!(cond_of(&wb, 5), "top10:10:top:pct");
    assert_eq!(cond_of(&wb, 7), "top10:15:bottom:pct");
    assert_eq!(cond_of(&wb, 9), "above_average:above:ne");
    assert_eq!(cond_of(&wb, 11), "above_average:below:ne");
    assert_eq!(cond_of(&wb, 13), "above_average:above:eq");
    assert_eq!(cond_of(&wb, 15), "above_average:below:eq");
}

/// 该列第 1..=21 行的数值
fn col_vals(col: u32) -> Vec<f64> {
    let wb = open_calc(SAMPLE).expect("open failed");
    (1..=21u32).map(|r| match wb.sheets[0].cells.get(r, col) {
        roe_model::calc::CellValue::Number(n) => n,
        other => panic!("非数值 {:?}", other),
    }).collect()
}

// 样本数据(B/D/F/H/J/L 列相同): 1..7, 10..20, 1,2,3 共 21 个,均值约 9.48

#[test]
fn top_bottom_n() {
    // top5 = 20,19,18,17,16 -> 第 14..18 行
    assert_eq!(idx(&hits(1)), vec![14, 15, 16, 17, 18], "B top5");
    // bottom5: 第 5 小值是 3,并列全部命中 -> 值<=3 的 6 格(第 1,2,3,19,20,21 行)
    assert_eq!(idx(&hits(3)), vec![1, 2, 3, 19, 20, 21], "D bottom5");
}

#[test]
fn top_bottom_percent() {
    let v = col_vals(5);
    let f = hits(5);
    let max_i = v.iter().cloned().fold(f64::MIN, f64::max);
    let min_i = v.iter().cloned().fold(f64::MAX, f64::min);
    for (i, h) in f.iter().enumerate() {
        if v[i] == max_i { assert!(*h, "F top10% 最大值应命中"); }
        if v[i] <= 5.0 { assert!(!*h, "F top10% 小值不应命中 行{}", i + 1); }
    }
    let h = hits(7);
    for (i, x) in h.iter().enumerate() {
        if v[i] == min_i { assert!(*x, "H bottom15% 最小值应命中 行{}", i + 1); }
        if v[i] >= 12.0 { assert!(!*x, "H bottom15% 大值不应命中 行{}", i + 1); }
    }
}

#[test]
fn above_below_average() {
    let v = col_vals(9);
    let avg = v.iter().sum::<f64>() / v.len() as f64;
    let exp_above: Vec<usize> = v.iter().enumerate().filter(|(_, x)| **x > avg).map(|(i, _)| i + 1).collect();
    let exp_below: Vec<usize> = v.iter().enumerate().filter(|(_, x)| **x < avg).map(|(i, _)| i + 1).collect();
    assert_eq!(idx(&hits(9)), exp_above, "J 高于均值");
    assert_eq!(idx(&hits(11)), exp_below, "L 低于均值");
}

#[test]
fn equal_average() {
    let v = col_vals(13);
    let avg = v.iter().sum::<f64>() / v.len() as f64;
    let exp_ge: Vec<usize> = v.iter().enumerate().filter(|(_, x)| **x >= avg).map(|(i, _)| i + 1).collect();
    assert_eq!(idx(&hits(13)), exp_ge, "N 高于等于均值");
    let v = col_vals(15);
    let avg = v.iter().sum::<f64>() / v.len() as f64;
    let exp_le: Vec<usize> = v.iter().enumerate().filter(|(_, x)| **x <= avg).map(|(i, _)| i + 1).collect();
    assert_eq!(idx(&hits(15)), exp_le, "P 低于等于均值");
}
