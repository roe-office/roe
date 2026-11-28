use std::io::Read;
fn main() {
    let p = "test_samples/xlsx/sc_xlsx_pivot-table__shared-dategroup.xlsx";
    let f = std::fs::File::open(p).unwrap();
    let mut z = zip::ZipArchive::new(f).unwrap();
    for name in ["xl/pivotTables/pivotTable1.xml", "xl/pivotTables/pivotTable2.xml"] {
        let mut s = String::new();
        z.by_name(name).unwrap().read_to_string(&mut s).unwrap();
        println!("{} -> {:?}", name, roe_parser::ooxml::pivot::parse_pivot_location(&s));
    }
}
