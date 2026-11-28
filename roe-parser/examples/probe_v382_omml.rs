use roe_model::impress::ShapeContent;
fn main() {
    for path in std::env::args().skip(1) {
        let bytes = std::fs::read(&path).expect("read");
        let p = roe_parser::ooxml::pptx::PptxParser::parse(&bytes).expect("parse");
        println!("#### {}", path);
        for (i, s) in p.slides.iter().enumerate() {
            for sh in &s.shapes {
                let desc = match &sh.content {
                    ShapeContent::Text(ps) => {
                        let t: Vec<String> = ps.iter().map(|pp| {
                            pp.runs.iter().map(|r| match &r.formula {
                                Some(f) => format!("[F latex={:?} w={:.1} h={:.1} d={:.1} base={}]", f.latex, f.width_pt, f.height_pt, f.depth_pt, f.base_pt),
                                None => format!("{:?}", r.text),
                            }).collect::<Vec<_>>().join("+")
                        }).collect();
                        format!("Text {:?}", t)
                    }
                    ShapeContent::Image(d) => format!("Image {}B", d.data.len()),
                    ShapeContent::Empty => "Empty".to_string(),
                    _ => "Other".to_string(),
                };
                println!("slide{} id={} pos=({:.0},{:.0},{:.0},{:.0}) {}", i, sh.id,
                    sh.position.x(), sh.position.y(), sh.position.w(), sh.position.h(), desc);
            }
        }
    }
}
