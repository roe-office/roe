use std::time::Instant;
use roe_api::test_support::open_calc_for_test as open_calc;
use roe_core::tile::CalcTileRenderer;

fn render(wb: &roe_model::calc::Workbook, si: usize, buf: &mut [u8]) -> f64 {
    let mut r = CalcTileRenderer::new(wb);
    r.sheet_idx = si;
    let t = Instant::now();
    let ok = r.render_viewport_into(0.0, 0.0, 3200, 1800, 200, 30.0, 18.0, buf);
    let d = t.elapsed().as_secs_f64() * 1000.0;
    assert!(ok, "render failed");
    d
}

fn main() {
    let path = std::env::args().nth(1).expect("需要 xlsx 路径");
    let mut wb = open_calc(&path).expect("open failed");
    let mut buf = vec![0u8; 3200usize * 1800 * 4];
    let si = 0usize;
    let m = wb.sheets[si].pivot.as_ref().expect("sheet0 不是透视表");
    println!("行字段={:?}", m.row_field_names);
    println!("列字段={:?} 完整列字段={:?}", m.col_field_names, m.col_fields_full);
    println!("已收起列字段={:?} node_state条数={}", m.collapsed_fields, m.node_state.len());
    println!("图表数={} 统计图数={}", wb.sheets[si].floating_charts.len(), wb.sheets[si].floating_stat_charts.len());
    let fields: Vec<String> = if m.col_fields_full.is_empty() { m.col_field_names.clone() } else { m.col_fields_full.clone() };
    println!("初始渲染: {:.0}ms {:.0}ms", render(&wb, si, &mut buf), render(&wb, si, &mut buf));
    if let Some(f) = fields.first() {
        for (i, collapsed) in [true, false, true, false].iter().enumerate() {
            let t = Instant::now();
            let r = roe_polars_bridge::pivot_toggle_collapse_in_place(&mut wb, si, f, *collapsed);
            let tm = t.elapsed().as_secs_f64() * 1000.0;
            let r1 = render(&wb, si, &mut buf);
            let r2 = render(&wb, si, &mut buf);
            println!("#{i} 列字段[{f}] collapsed={collapsed} 重算={:.0}ms ok={} 之后渲染 {:.0}ms {:.0}ms", tm, r.is_ok(), r1, r2);
            if let Err(e) = r { println!("  错误: {e}"); }
        }
    } else {
        println!("没有列字段,不测列折叠");
    }
}
