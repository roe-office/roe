use roe_api::test_support::open_calc_for_test as open_calc;
use roe_calc::cached_evaluator::CachedEvaluator;
use roe_core::formula_hook::FormulaEvaluator;
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let wb = open_calc(&args[1]).expect("open failed");
    let sh = &wb.sheets[0];
    let ev = CachedEvaluator::new(&wb);
    // (公式, 当前格(行,列) 从0开始, 锚点)
    let cases: Vec<(&str, Option<(u32,u32)>, Option<(u32,u32)>)> = vec![
        ("ISEVEN($A$1+ROW())", Some((10,0)), Some((9,0))),
        ("ISEVEN($A$1+ROW())", Some((9,0)),  Some((9,0))),
        ("ISEVEN(12)", None, None),
        ("ISEVEN($A$1+ROW())", None, None),
        ("ROW()", Some((10,0)), Some((9,0))),
        ("ROW()", None, None),
        ("$A$1+ROW()", Some((10,0)), Some((9,0))),
        ("MOD($A$1+ROW(),2)=0", Some((10,0)), Some((9,0))),
        ("$A$1", None, None),
    ];
    for (f, cell, anchor) in cases {
        let r = ev.evaluate(f, &wb, sh, cell, anchor);
        println!("P347E {:<28} cell={:?} anchor={:?} => {:?}", f, cell, anchor, r);
    }
}
