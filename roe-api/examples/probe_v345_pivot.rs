use roe_api::test_support::open_calc_for_test as open_calc;
fn main() {
    let path = std::env::args().nth(1).expect("path");
    let wb = open_calc(&path).expect("open failed");
    for (i, sh) in wb.sheets.iter().enumerate() {
        if let Some(pv) = &sh.pivot {
            println!("P345 sheet{} {} base=({},{}) data_row_start={} data_col_start={} layout={:?} row_names={:?} col_names={:?} values={} data_on_rows={} filters={}",
                i, sh.name, pv.base_row, pv.base_col, pv.data_row_start, pv.data_col_start,
                pv.layout_mode, pv.row_field_names, pv.col_field_names,
                pv.value_fields.len(), pv.data_on_rows, pv.filter_fields.len());
        }
    }
}
