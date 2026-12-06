use std::ffi::CStr;

#[test]
fn pivot_config_survives_duplicate_source_header_104083() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../test_samples/xlsx/sc_data_xlsx__forum-mso-de-104083.xlsx");
    let bytes = std::fs::read(path).expect("read sample");
    let h = roe_api::roe_open_document_from_bytes(bytes.as_ptr(), bytes.len(), 5);
    assert!(h != 0, "open failed");
    let p = roe_api::roe_get_pivot_config(h, 0);
    assert!(!p.is_null(), "pivot config 不应为 NULL(源表有重名列 Menge)");
    let s = unsafe { CStr::from_ptr(p) }.to_string_lossy().to_string();
    roe_api::roe_free_string(p);
    let v: serde_json::Value = serde_json::from_str(&s).expect("json");
    let fields: Vec<String> = v["fields"].as_array().expect("fields").iter().map(|x| x.as_str().unwrap().to_string()).collect();
    assert_eq!(fields.len(), 6, "字段应为源表4列+派生2列, 实际 {:?}", fields);
    let cols: Vec<String> = v["cols"].as_array().expect("cols").iter().map(|x| x.as_str().unwrap().to_string()).collect();
    assert_eq!(cols, vec!["Jahre", "Quartale", "Datum"], "列区域应为完整三层, 实际 {:?}", cols);
    for need in ["Datum", "Menge", "Beleg/Position", "KW", "Quartale", "Jahre"] {
        assert!(fields.iter().any(|f| f == need), "缺字段 {need}, 实际 {:?}", fields);
    }
}
