fn main() {
    for p in std::env::args().skip(1) {
        let wb = roe_api::test_support::open_calc_for_test(&p).expect("open");
        for sh in wb.sheets.iter() {
            if let Some(pv) = &sh.pivot {
                println!("{} base_row={} base_col={} last_row={} last_col={} drs={} dcs={} cells_rect={:?}",
                    p.rsplit('/').next().unwrap(), pv.base_row, pv.base_col, pv.last_row, pv.last_col,
                    pv.data_row_start, pv.data_col_start, pv.cells_rect);
            }
        }
    }
}
