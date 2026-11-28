use roe_model::calc::{CellValue, Sheet};
fn main() {
    let mut sh = Sheet::default();
    let rows: [[f64; 4]; 4] = [[1.,1.,3.,7.],[2.,1.,3.,2.],[3.,2.,4.,6.],[4.,2.,5.,10.]];
    for (c, h) in ["A","B","C","D"].iter().enumerate() { sh.cells.set(0, c as u32, CellValue::Text(h.to_string())); }
    for (r, row) in rows.iter().enumerate() { for (c, v) in row.iter().enumerate() { sh.cells.set(r as u32 + 1, c as u32, CellValue::Number(*v)); } }
    for r in 3..=6u32 { for c in 6..=10u32 { sh.cells.set(r, c, CellValue::Text("x".into())); } }
    for r in 3..=6u32 { for c in 6..=10u32 { sh.cells.set(r, c, CellValue::Empty); } }
    let df = roe_polars_bridge::sheet_to_dataframe(&sh).unwrap();
    println!("清成 Empty 后 shape={:?}", df.shape());
    println!("A 列 = {:?}", df.column("A").unwrap());
}
