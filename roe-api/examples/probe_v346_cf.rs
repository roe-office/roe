use roe_api::test_support::open_calc_for_test as open_calc;
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let wb = open_calc(&args[1]).expect("open failed");
    let sh = &wb.sheets[0];
    // (行,列) 均从 0 开始: F4=(3,5) F6=(5,5) I4=(3,8) D4=(3,3) F5=(4,5) F7=(6,5)
    for (name, r, c) in [("F4",3u32,5u32),("F6",5,5),("I4",3,8),("D4",3,3),("F5",4,5),("F7",6,5)] {
        println!("P346 {} = {:?}", name, sh.cells.get(r, c));
    }
    println!("P346 条件格式规则数 = {}", sh.cond_formats.len());
    for (i, r) in sh.cond_formats.iter().enumerate() {
        println!("P346 规则{} range={:?} kind={:?}", i, r.range, r.kind);
    }
}
