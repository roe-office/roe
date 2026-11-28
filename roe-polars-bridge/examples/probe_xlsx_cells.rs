use calamine::{open_workbook_auto, Data, Reader};
fn main() {
    let d = std::env::args().nth(1).expect("目录参数");
    for (f, r, c) in [("orders_part_01.xlsx", 51usize, 0usize), ("orders_part_03.xlsx", 21, 2), ("orders_part_05.xlsx", 81, 2)] {
        let p = format!("{d}/{f}");
        let mut wb = open_workbook_auto(&p).unwrap();
        let name = wb.sheet_names()[0].clone();
        let range = wb.worksheet_range(&name).unwrap();
        let cell = range.get((r, c));
        println!("CALAMINE {f} ({r},{c}) Debug: {:?}", cell);
        if let Some(Data::DateTime(dt)) = cell {
            println!("CALAMINE {f} Display(cell_to_string 实际输出): {}", dt);
        }
    }
}
