fn main() {
    for p in std::env::args().skip(1) {
        let wb = roe_api::test_support::open_calc_for_test(&p).expect("open");
        let short = p.rsplit('/').next().unwrap_or(&p);
        for (si, sh) in wb.sheets.iter().enumerate() {
            if let Some(pv) = &sh.pivot {
                println!("{} sheet{} layout={:?} dcs={} drs={} rows={:?} cols={:?} data_on_rows={} nvals={}",
                    short, si, pv.layout_mode, pv.data_col_start, pv.data_row_start,
                    pv.row_field_names, pv.col_field_names, pv.data_on_rows, pv.value_fields.len());
            }
        }
    }
}
