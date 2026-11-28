fn main() {
    let names = [
        "sc_data_xlsx__pivottable_bool_field_filter",
        "sc_data_xlsx__pivottable_double_field_filter",
        "sc_data_xlsx__pivottable_string_field_filter",
        "sc_data_xlsx__pivottable_date_field_filter",
        "sc_xlsx_pivot-table__shared-group-field",
        "sc_xlsx_pivot-table__shared-dategroup",
    ];
    for n in names {
        let p = format!("test_samples/xlsx/{}.xlsx", n);
        let wb = roe_parser::ooxml::xlsx::XlsxParser::parse(&std::fs::read(&p).unwrap()).unwrap();
        for (i, sh) in wb.sheets.iter().enumerate() {
            if let Some(m) = sh.pivot.as_ref() {
                println!("{} sheet{} data_on_rows={} col_fields={} row_fields={} filter_fields={} data_row_start={} values={:?}",
                    n, i, m.data_on_rows, m.col_field_names.len(), m.row_field_names.len(),
                    m.filter_fields.len(), m.data_row_start,
                    m.value_fields.iter().map(|v| v.name.clone()).collect::<Vec<_>>());
            }
        }
    }
}
