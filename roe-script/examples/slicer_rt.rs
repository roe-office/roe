fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (src, dst) = (&a[1], &a[2]);
    let bytes = std::fs::read(src).unwrap();
    let wb = match roe_parser::RoeDocument::open_xlsx_bytes(&bytes).expect("parse") {
        roe_parser::RoeDocument::Calc(wb) => wb, _ => panic!("not calc") };
    for (i, s) in wb.sheets.iter().enumerate() {
        if let Some(m) = s.pivot.as_ref() {
            println!("sheet {i} '{}' filters={:?}", s.name, m.field_filters);
            for sl in &m.slicers { println!("  {:?}", sl); }
        }
    }
    let out = roe_parser::ooxml::xlsx_writer::XlsxWriter::write(&wb).expect("write");
    std::fs::write(dst, &out).unwrap();
    println!("written {} bytes -> {dst}", out.len());
}
