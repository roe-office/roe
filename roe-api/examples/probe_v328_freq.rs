fn main() {
    let path = "test_samples/xlsx/sc_data_xlsx__forum-mso-en4-134670.xlsx";
    let data = std::fs::read(path).expect("read");
    let mut doc = roe_parser::RoeDocument::open_xlsx_bytes(&data).expect("parse");
    let _e = roe_api::document::init_calc_engine_for_doc(&mut doc);
    let wb = match doc { roe_parser::RoeDocument::Calc(wb) => wb, _ => panic!("not calc") };
    let dd = "'Data Dump'!";
    let layers: Vec<(&str, String)> = vec![
        ("L0 COUNTA A:A", format!("COUNTA({dd}A:A)")),
        ("L1 SUM(MATCH(B:B,B:B,0))", format!("SUM(MATCH({dd}B:B,{dd}B:B,0))")),
        ("L2 SUM(IF(A:A=A2,1,0))", format!("SUM(IF({dd}A:A=A2,1,0))")),
        ("L3 SUM(IF(A:A=A2,MATCH))", format!("SUM(IF({dd}A:A=A2,MATCH({dd}B:B,{dd}B:B,0)))")),
        ("L4 SUM(IFERROR(L3,\"\"))", format!("SUM(IFERROR(IF({dd}A:A=A2,MATCH({dd}B:B,{dd}B:B,0)),\"\"))")),
        ("L5 SUM(ROW(A1:A1000)-ROW(A1)+1)", format!("SUM(ROW({dd}A1:A1000)-ROW({dd}A1)+1)")),
        ("L6 SUM(FREQUENCY({1,2,3},{2}))", "SUM(FREQUENCY({1,2,3,4,5},{2,4}))".to_string()),
        ("L7 SUM(FREQUENCY(IFERROR(..),ROW..))", format!("SUM(FREQUENCY(IFERROR(IF({dd}A:A=A2,MATCH({dd}B:B,{dd}B:B,0)),\"\"),ROW({dd}A1:A1000)-ROW({dd}A1)+1))")),
        ("L8 SUM(SIGN(L7 inner))", format!("SUM(SIGN(FREQUENCY(IFERROR(IF({dd}A:A=A2,MATCH({dd}B:B,{dd}B:B,0)),\"\"),ROW({dd}A1:A1000)-ROW({dd}A1)+1)))")),
    ];
    let si = wb.sheets.iter().position(|s| s.name == "Sheet2").expect("Sheet2");
    for (name, f) in layers {
        let r = roe_calc::formula_engine::eval_formula_with_deps_with_resolver_and_cell(
            roe_calc::formula_engine::SheetResolver::new(&wb, &wb.sheets[si].name), &f, Some((2, 2)));
        println!("{:<40} => {:?}", name, r.0);
    }
}
