//! v358:df_load_file -> df_save_as -> df_concat -> df_to_sheet 真实调用链(LocalExecutor)。
//! 夹具在 roe-agent/tests/fixtures/(已入库,生成脚本同目录),缺失时直接失败(不静默通过)。

use std::sync::Arc;
use roe_agent::executor::{LocalExecutor, ScriptExecutor};
use roe_agent::workspace::WorkspaceContext;

fn setup(files: &[&str]) -> LocalExecutor {
    let root = tempfile::tempdir().expect("tmp").keep();
    let ws = WorkspaceContext::open_or_create(&root).expect("ws");
    let inputs = root.join("inputs");
    std::fs::create_dir_all(&inputs).expect("mkdir inputs");
    for f in files {
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures").join(f);
        assert!(
            src.exists(),
            "夹具缺失: {} (应在仓库 roe-agent/tests/fixtures/ 下,生成脚本见同目录 generate_data.py)",
            src.display()
        );
        std::fs::copy(&src, inputs.join(f)).expect("copy fixture");
    }
    let h = roe_api::document::new_document_impl(2);
    assert_ne!(h, 0);
    LocalExecutor::new(h, Arc::new(ws))
}

/// 2 文件:load+save_as -> df_concat -> df_to_sheet。
/// 断言:合并行数 = 两文件行数之和(表头只算一次);00123 仍为文本;save_as/concat 均未返回 err。
#[test]
fn concat_two_files_end_to_end() {
    let ex = setup(&["orders_part_01.xlsx", "orders_part_02.xlsx"]);
    let script = r##"
fn cnt(idx) {
    let n = 0;
    for row in 0..400 {
        if get_cell(idx, row, 0) != "" { n += 1; }
    }
    n
}
let r = df_load_file("/inputs/orders_part_01.xlsx");
if r != "ok" { throw "load1: " + r; }
r = df_save_as("p1");
if r.starts_with("err") { throw "save_as p1: " + r; }
let s1 = df_to_sheet("s1");
if s1 < 0 { throw "to_sheet s1 failed"; }

r = df_load_file("/inputs/orders_part_02.xlsx");
if r != "ok" { throw "load2: " + r; }
r = df_save_as("p2");
if r.starts_with("err") { throw "save_as p2: " + r; }
let s2 = df_to_sheet("s2");
if s2 < 0 { throw "to_sheet s2 failed"; }

r = df_concat("[\"p1\",\"p2\"]");
if r.starts_with("err") { throw "concat: " + r; }
let m = df_to_sheet("merged");
if m < 0 { throw "to_sheet merged failed"; }

let c1 = cnt(s1);
let c2 = cnt(s2);
let cm = cnt(m);
let hdr = get_cell(s1, 0, 0) == "订单号";
let expect = if hdr { c1 + c2 - 1 } else { c1 + c2 };
if cm != expect { throw "rows mismatch: c1=" + c1 + " c2=" + c2 + " cm=" + cm + " expect=" + expect; }

let dump = "";
for row in 0..400 { dump += "[" + get_cell(m, row, 0) + "]"; }
if !dump.contains("[00123]") { throw "merged lost 00123"; }
if dump.contains("[123]") { throw "merged ate leading zero"; }
"c1=" + c1 + " c2=" + c2 + " cm=" + cm + " hdr=" + hdr + " concat=" + r
"##;
    let out = futures::executor::block_on(ex.execute(script.into())).expect("script ok");
    eprintln!("e2e: {}", out.script_result);
}

/// 不存在的数据集名:df_concat 应返回 err:,不 panic。
#[test]
fn concat_unknown_dataset_returns_err() {
    let ex = setup(&[]);
    let out = futures::executor::block_on(
        ex.execute(r##"df_concat("[\"nope_a\",\"nope_b\"]")"##.into()),
    )
    .expect("script ok");
    let s = out.script_result.to_string();
    eprintln!("e2e: {s}");
    assert!(s.contains("err:") && s.contains("nope_a"), "应返回 err 且指出数据集名: {s}");
}
