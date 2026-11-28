use roe_api::test_support::open_calc_for_test as open_calc;
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let wb = open_calc(&args[1]).expect("open failed");
    for (si, sh) in wb.sheets.iter().enumerate() {
        let mut with_bg = 0; let mut shown = 0;
        for ((r, c), f) in sh.cell_formats.iter() {
            if f.bg_color.is_some() {
                with_bg += 1;
                if shown < 4 { println!("P347B sheet{} ({},{}) bg={:?}", si, r, c, f.bg_color); shown += 1; }
            }
        }
        println!("P347B sheet{} cell_formats={} 其中有bg={} col_style有bg={}", si, sh.cell_formats.len(), with_bg,
            sh.col_style.iter().filter(|o| o.as_ref().map(|f| f.bg_color.is_some()).unwrap_or(false)).count());
    }
}
