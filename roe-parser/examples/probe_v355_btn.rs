fn main() {
    for path in std::env::args().skip(1) {
        let bytes = std::fs::read(&path).expect("read");
        let doc = roe_parser::RoeDocument::open_xlsx_bytes(&bytes).expect("parse");
        let wb = match doc { roe_parser::RoeDocument::Calc(wb) => wb, _ => panic!("not calc") };
        println!("##### {}", path);
        for s in &wb.sheets {
            if let Some(p) = &s.pivot {
                println!("sheet={}", s.name);
                println!("base_row={} base_col={} last_row={} last_col={}", p.base_row, p.base_col, p.last_row, p.last_col);
                println!("data_row_start={} data_col_start={} data_on_rows={}", p.data_row_start, p.data_col_start, p.data_on_rows);
                println!("filter_row_start={} filter_fields={}", p.filter_row_start, p.filter_fields.len());
                println!("row_fields={:?}", p.row_field_names);
                println!("col_fields={:?}", p.col_field_names);
                println!("value_fields={:?}", p.value_fields.iter().map(|f| &f.name).collect::<Vec<_>>());
                println!("layout_mode={:?} header_layers_extra={}", p.layout_mode, p.header_layers_extra);
                let lbl = if p.data_row_start > 0 { p.base_row + p.data_row_start - 1 } else { 0 };
                println!("=> 行字段按钮所在行(0起)={}  列={}", lbl, p.base_col);
            }
        }
    }
}
