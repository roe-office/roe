//! v356:经生产调用链(LocalExecutor -> execute_script_with_exports -> media_source)验证虚拟路径加载。
//! 夹具用 /tmp/test_xlsx(generate_data.py 生成);不存在则跳过。

use std::sync::Arc;
use roe_agent::executor::{LocalExecutor, ScriptExecutor};
use roe_agent::workspace::WorkspaceContext;

#[test]
fn df_load_file_accepts_inputs_virtual_path() {
    let src = std::path::Path::new("/tmp/test_xlsx/orders_part_01.xlsx");
    if !src.exists() {
        eprintln!("SKIP: {} 不存在", src.display());
        return;
    }
    let root = tempfile::tempdir().expect("tmp").keep();
    let ws = WorkspaceContext::open_or_create(&root).expect("ws");
    let inputs = root.join("inputs");
    std::fs::create_dir_all(&inputs).expect("mkdir inputs");
    std::fs::copy(src, inputs.join("orders_part_01.xlsx")).expect("copy");

    let h = roe_api::document::new_document_impl(2);
    assert_ne!(h, 0);
    let ex = LocalExecutor::new(h, Arc::new(ws));

    let out = futures::executor::block_on(
        ex.execute(r#"let r = df_load_file("/inputs/orders_part_01.xlsx"); if r != "ok" { throw r; } df_info()"#.into()),
    )
        .expect("df_load_file via virtual path should succeed");
    eprintln!("df_info result: {}", out.script_result);
    let s = out.script_result.to_string();
    assert!(s.contains("订单号"), "列名里应有订单号: {s}");
}

#[test]
fn df_load_file_missing_virtual_path_is_error() {
    let root = tempfile::tempdir().expect("tmp").keep();
    let ws = WorkspaceContext::open_or_create(&root).expect("ws");
    let h = roe_api::document::new_document_impl(2);
    let ex = LocalExecutor::new(h, Arc::new(ws));
    let r = futures::executor::block_on(
        ex.execute(r#"let r = df_load_file("/inputs/nope.xlsx"); if r != "ok" { throw r; } r"#.into()),
    );
    let e = format!("{:?}", r.as_ref().err());
    assert!(r.is_err(), "不存在的文件应报错");
    assert!(e.contains("nope.xlsx") || e.contains("nope"), "错误消息应含文件名: {e}");
}


/// 前导零保真:part_01 的 A52 是文本 "00123"。经虚拟路径加载并写回 sheet 后,
/// 必须仍有一格恰好为 "00123",且不能出现被吃成 "123" 的格子。
#[test]
fn leading_zero_order_id_survives_load_and_write() {
    let src = std::path::Path::new("/tmp/test_xlsx/orders_part_01.xlsx");
    if !src.exists() {
        eprintln!("SKIP: {} 不存在", src.display());
        return;
    }
    let root = tempfile::tempdir().expect("tmp").keep();
    let ws = WorkspaceContext::open_or_create(&root).expect("ws");
    let inputs = root.join("inputs");
    std::fs::create_dir_all(&inputs).expect("mkdir inputs");
    std::fs::copy(src, inputs.join("orders_part_01.xlsx")).expect("copy");

    let h = roe_api::document::new_document_impl(2);
    assert_ne!(h, 0);
    let ex = LocalExecutor::new(h, Arc::new(ws));

    let script = r#"
let r = df_load_file("/inputs/orders_part_01.xlsx");
if r != "ok" { throw r; }
let idx = df_to_sheet("导入");
if idx < 0 { throw "df_to_sheet failed"; }
let out = "";
for row in 0..200 {
    out += "[" + get_cell(idx, row, 0) + "]";
}
out
"#;
    let out = futures::executor::block_on(ex.execute(script.into())).expect("script ok");
    let s = out.script_result.to_string();
    eprintln!("col0 dump: {s}");
    assert!(s.contains("00123"), "应保留文本 00123: {s}");
    assert!(!s.contains("[123]"), "不应出现被吃掉前导零的 123: {s}");
}
