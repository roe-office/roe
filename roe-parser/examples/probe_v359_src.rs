fn main() {
    let path = std::env::args().nth(1).unwrap();
    let bytes = std::fs::read(&path).unwrap();
    let doc = roe_parser::RoeDocument::open_xlsx_bytes(&bytes).unwrap();
    let wb = match doc { roe_parser::RoeDocument::Calc(wb) => wb, _ => panic!() };
    for (i, s) in wb.sheets.iter().enumerate() {
        println!("sheet {} name={} pivot={}", i, s.name, s.pivot.is_some());
        if let Some(p) = &s.pivot {
            println!("  source_sheet={} source_ref={:?} cells_rect={:?} base=({},{})", p.source_sheet, p.source_ref, p.cells_rect, p.base_row, p.base_col);
        }
        print!("  row0:");
        for c in 0..14u32 { print!(" [{:?}]", s.cells.get(0, c)); }
        println!();
    }
}
