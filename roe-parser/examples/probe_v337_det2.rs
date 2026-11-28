use std::collections::BTreeMap;
fn dump(bytes: &[u8]) -> BTreeMap<(usize, u32, u32), String> {
    let wb = roe_parser::ooxml::xlsx::XlsxParser::parse(bytes).unwrap();
    let mut m = BTreeMap::new();
    for (i, sh) in wb.sheets.iter().enumerate() {
        for r in 0..80u32 { for c in 0..30u32 {
            let v = sh.cells.get(r, c);
            if !matches!(v, roe_model::calc::CellValue::Empty) {
                m.insert((i, r, c), format!("{:?}", v));
            }
        }}
    }
    m
}
fn main() {
    let names = [
        "sc_xlsx_pivot-table__shared-group-field",
        "sc_data_xlsx__pivot_table_first_header_row",
    ];
    for n in names {
        let bytes = std::fs::read(format!("test_samples/xlsx/{n}.xlsx")).unwrap();
        let first = dump(&bytes);
        println!("#### {n}  (首次 {} 个非空格)", first.len());
        let mut shown = 0;
        for k in 0..12 {
            let cur = dump(&bytes);
            if cur == first { continue; }
            println!("  -- 第 {} 次与首次不同:", k + 1);
            for (key, v) in &cur {
                if first.get(key) != Some(v) {
                    println!("     新 {:?} = {}  (首次: {:?})", key, v, first.get(key));
                }
            }
            for (key, v) in &first {
                if !cur.contains_key(key) { println!("     缺 {:?} (首次是 {})", key, v); }
            }
            shown += 1;
            if shown >= 2 { break; }
        }
        if shown == 0 { println!("  12 次全相同"); }
    }
}
