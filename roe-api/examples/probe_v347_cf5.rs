use roe_api::test_support::open_calc_for_test as open_calc;
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let wb = open_calc(&args[1]).expect("open failed");
    let sh = &wb.sheets[0];
    for (name, r, c) in [("A1",0u32,0u32),("A10",9,0),("A11",10,0)] {
        println!("P347 {} = {:?}", name, sh.cells.get(r, c));
    }
    println!("P347 条件格式规则数 = {}", sh.cond_formats.len());
    for (i, r) in sh.cond_formats.iter().enumerate() {
        println!("P347 规则{} {:?}", i, r);
    }
}
