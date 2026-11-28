use roe_api::test_support::open_calc_for_test as open_calc;
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let wb = open_calc(&args[1]).expect("open failed");
    let sh = &wb.sheets[0];
    for r in 0..10u32 {
        println!("P346C A{} = {:?}", r + 1, sh.cells.get(r, 0));
    }
}
