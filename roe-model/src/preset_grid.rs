// ROE-MOD(v373): 自动生成，来源 presetShapeDefinitions.xml，勿手改。(RPPT-004)
// 每个 <a:path> 一段：(命令数, 网格宽, 网格高)，0 表示该轴无网格。
use crate::common::PathCommand as P;

pub fn grid_segs(name: &str) -> Option<&'static [(usize, f64, f64)]> {
    match name {
        "chartPlus" => Some(&[(4, 10.0, 10.0), (5, 10.0, 10.0)]),
        "chartStar" => Some(&[(6, 10.0, 10.0), (5, 10.0, 10.0)]),
        "chartX" => Some(&[(4, 10.0, 10.0), (5, 10.0, 10.0)]),
        "flowChartCollate" => Some(&[(7, 2.0, 2.0)]),
        "flowChartDecision" => Some(&[(5, 2.0, 2.0)]),
        "flowChartDisplay" => Some(&[(6, 6.0, 6.0)]),
        "flowChartDocument" => Some(&[(5, 21600.0, 21600.0)]),
        "flowChartExtract" => Some(&[(4, 2.0, 2.0)]),
        "flowChartInputOutput" => Some(&[(5, 5.0, 5.0)]),
        "flowChartInternalStorage" => Some(&[(5, 1.0, 1.0), (4, 8.0, 8.0), (5, 1.0, 1.0)]),
        "flowChartMagneticDisk" => Some(&[(5, 6.0, 6.0), (2, 6.0, 6.0), (5, 6.0, 6.0)]),
        "flowChartMagneticDrum" => Some(&[(6, 6.0, 6.0), (2, 6.0, 6.0), (6, 6.0, 6.0)]),
        "flowChartManualInput" => Some(&[(5, 5.0, 5.0)]),
        "flowChartManualOperation" => Some(&[(5, 5.0, 5.0)]),
        "flowChartMerge" => Some(&[(4, 2.0, 2.0)]),
        "flowChartMultidocument" => Some(&[(19, 21600.0, 21600.0), (15, 21600.0, 21600.0), (13, 21600.0, 21600.0)]),
        "flowChartOfflineStorage" => Some(&[(4, 2.0, 2.0), (2, 5.0, 5.0), (4, 2.0, 2.0)]),
        "flowChartOffpageConnector" => Some(&[(6, 10.0, 10.0)]),
        "flowChartOnlineStorage" => Some(&[(6, 6.0, 6.0)]),
        "flowChartPredefinedProcess" => Some(&[(5, 1.0, 1.0), (4, 8.0, 8.0), (5, 1.0, 1.0)]),
        "flowChartPreparation" => Some(&[(7, 10.0, 10.0)]),
        "flowChartProcess" => Some(&[(5, 1.0, 1.0)]),
        "flowChartPunchedCard" => Some(&[(6, 5.0, 5.0)]),
        "flowChartPunchedTape" => Some(&[(7, 20.0, 20.0)]),
        "flowChartSort" => Some(&[(5, 2.0, 2.0), (2, 2.0, 2.0), (5, 2.0, 2.0)]),
        "flowChartTerminator" => Some(&[(6, 21600.0, 21600.0)]),
        "irregularSeal1" => Some(&[(25, 21600.0, 21600.0)]),
        "irregularSeal2" => Some(&[(29, 21600.0, 21600.0)]),
        "lightningBolt" => Some(&[(12, 21600.0, 21600.0)]),
        _ => None,
    }
}

pub fn apply_grid_scale(name: &str, cmds: &mut [P], w: f64, h: f64) {
    let segs = match grid_segs(name) { Some(s) => s, None => return };
    let total: usize = segs.iter().map(|s| s.0).sum();
    if total != cmds.len() { return; }
    let mut i = 0usize;
    for &(n, gw, gh) in segs {
        let sx = if gw > 0.0 { (w / gw) as f32 } else { 1.0 };
        let sy = if gh > 0.0 { (h / gh) as f32 } else { 1.0 };
        if sx != 1.0 || sy != 1.0 {
            for c in cmds[i..i + n].iter_mut() {
                *c = match *c {
                    P::MoveTo { x, y } => P::MoveTo { x: x * sx, y: y * sy },
                    P::LineTo { x, y } => P::LineTo { x: x * sx, y: y * sy },
                    P::CubicTo { x1, y1, x2, y2, x, y } => P::CubicTo { x1: x1 * sx, y1: y1 * sy, x2: x2 * sx, y2: y2 * sy, x: x * sx, y: y * sy },
                    P::QuadTo { x1, y1, x, y } => P::QuadTo { x1: x1 * sx, y1: y1 * sy, x: x * sx, y: y * sy },
                    P::ArcTo { cx, cy, rx, ry, start_deg, sweep_deg } => P::ArcTo { cx: cx * sx, cy: cy * sy, rx: rx * sx, ry: ry * sy, start_deg, sweep_deg },
                    P::Close => P::Close,
                };
            }
        }
        i += n;
    }
}
