fn main() {
    let p = std::env::args().nth(1).expect("需要文件路径");
    let wb = roe_parser::ooxml::xlsx::XlsxParser::parse(&std::fs::read(&p).unwrap()).unwrap();
    for sh in wb.sheets.iter() {
        println!("PROBE ## sheet {}", sh.name);
        if let Some(pv) = &sh.pivot {
            println!("PROBE pivot base_row={} base_col={} last_row={} last_col={} filters={} data_row_start={} cells_rect={:?}",
                pv.base_row, pv.base_col, pv.last_row, pv.last_col, pv.filter_fields.len(), pv.data_row_start, pv.cells_rect);
        }
        for r in 0..20u32 {
            let mut line = String::new();
            for c in 0..10u32 {
                let t = match sh.cells.get(r, c) {
                    roe_model::calc::CellValue::Text(t) => t.to_string(),
                    roe_model::calc::CellValue::Number(n) => n.to_string(),
                    roe_model::calc::CellValue::Empty => "·".to_string(),
                    _ => "?".to_string(),
                };
                line.push_str(&format!("{:<10}|", t.chars().take(9).collect::<String>()));
            }
            println!("PROBE 行{:>2}: {}", r + 1, line);
        }
    }
}
