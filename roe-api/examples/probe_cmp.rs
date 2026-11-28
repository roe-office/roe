use std::io::Write;
fn col_name(mut c: u32) -> String {
    let mut s = String::new();
    loop {
        s.insert(0, (b'A' + (c % 26) as u8) as char);
        if c < 26 { break; }
        c = c / 26 - 1;
    }
    s
}
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let wb = roe_api::test_support::open_calc_for_test(&args[1]).expect("open");
    let mut out = std::fs::File::create(&args[2]).unwrap();
    for (si, sh) in wb.sheets.iter().enumerate() {
        for r in 0..400u32 {
            for c in 0..80u32 {
                let v = sh.cells.get(r, c);
                if let roe_model::calc::CellValue::Formula { source, cached, .. } = &v {
                    writeln!(out, "{}\t{}{}\t{}\t{:?}", si, col_name(c), r + 1, source.replace('\t', " "), cached).unwrap();
                }
            }
        }
    }
}
