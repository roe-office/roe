use roe_parser::ooxml::pptx::PptxParser;
use roe_parser::ooxml::pptx_writer::PptxWriter;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let input = args.get(1).expect("usage: probe_v383_export <in.pptx> <out.pptx>");
    let output = args.get(2).expect("usage: probe_v383_export <in.pptx> <out.pptx>");
    let data = std::fs::read(input).expect("read input");
    let prs = PptxParser::parse(&data).expect("parse");
    let bytes = PptxWriter::write(&prs).expect("write");
    std::fs::write(output, &bytes).expect("write output");
    println!("saved {} ({} bytes)", output, bytes.len());
}
