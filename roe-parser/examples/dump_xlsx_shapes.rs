use roe_parser::ooxml::xlsx::XlsxParser;

fn main() {
    let path = std::env::args().nth(1).expect("用法: dump_xlsx_shapes <file.xlsx>");
    let bytes = std::fs::read(&path).unwrap();
    let wb = XlsxParser::parse(&bytes).unwrap();
    for (si, sh) in wb.sheets.iter().enumerate() {
        println!("sheet[{si}] floating_shapes={} images={} charts={} stat={}",
            sh.floating_shapes.len(), sh.floating_images.len(),
            sh.floating_charts.len(), sh.floating_stat_charts.len());
        for s in &sh.floating_shapes {
            println!("  id={} x={:.2} y={:.2} w={:.2} h={:.2} rot={} hidden={}",
                s.id, s.x_pt, s.y_pt, s.width_pt, s.height_pt, s.rot, s.hidden);
            println!("    geometry={:?}", s.geometry);
            println!("    fill={:?}", s.fill);
            println!("    stroke={:?}", s.stroke);
        }
    }
}
