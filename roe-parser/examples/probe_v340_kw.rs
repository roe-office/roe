use roe_model::calc::CellValue;
fn main() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../test_samples/xlsx/sc_data_xlsx__forum-mso-de-104083.xlsx");
    let wb = roe_parser::ooxml::xlsx::XlsxParser::parse(&std::fs::read(path).unwrap()).unwrap();
    let sh = wb.sheets.iter().find(|s| s.name == "Matrix Abgänge").expect("源表");
    for r in 0..5u32 {
        println!("D{} = {:?}", r + 1, sh.cells.get(r, 3));
    }
    for r in 1..4u32 {
        println!("A{} = {:?}", r + 1, sh.cells.get(r, 0));
    }
    let (mut empty, mut num, mut other) = (0, 0, 0);
    for r in 1..2304u32 {
        let v = sh.cells.get(r, 3);
        let inner = match &v { CellValue::Formula { cached, .. } => (**cached).clone(), o => o.clone() };
        match inner { CellValue::Empty => empty += 1, CellValue::Number(_) => num += 1, _ => other += 1 }
    }
    println!("D2:D2304 缓存值: 空={} 数字={} 其他={}", empty, num, other);
}
