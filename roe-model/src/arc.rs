//! 椭圆弧 → 三次贝塞尔(纯函数,不依赖任何渲染库)。
//!
//! 输入沿用 `common::PathCommand::ArcTo` 的字段语义:
//! 圆心 (cx,cy)、半径 (rx,ry),`start`/`sweep` 为 OOXML 原始单位 1/60000 度。
//! 每段扫角 ≤90°,控制点系数 4/3·tan(Δ/4);rx≠ry 时按仿射缩放仍然成立。
//! 返回 (弧起点, 各段 [x1,y1,x2,y2,x,y]),坐标与输入同一坐标系,
//! 调用方自行做 `*scale + offset` 映射后交给 cubic_to。

pub fn arc_to_cubics(
    cx: f32, cy: f32, rx: f32, ry: f32,
    start_60000: f32, sweep_60000: f32,
) -> ([f32; 2], Vec<[f32; 6]>) {
    let (cx, cy, rx, ry) = (cx as f64, cy as f64, rx as f64, ry as f64);
    let a0 = (start_60000 as f64 / 60000.0).to_radians();
    let sweep = (sweep_60000 as f64 / 60000.0).to_radians();
    let p0 = [(cx + rx * a0.cos()) as f32, (cy + ry * a0.sin()) as f32];
    let mut out: Vec<[f32; 6]> = Vec::new();
    if !a0.is_finite() || !sweep.is_finite() || sweep.abs() < 1e-9 {
        return (p0, out);
    }
    let n = ((sweep.abs() / std::f64::consts::FRAC_PI_2) - 1e-9).ceil().max(1.0) as usize;
    let seg = sweep / n as f64;
    let k = (4.0 / 3.0) * (seg / 4.0).tan();
    for i in 0..n {
        let s = a0 + seg * i as f64;
        let e = s + seg;
        let (cs, ss) = (s.cos(), s.sin());
        let (ce, se) = (e.cos(), e.sin());
        let x0 = cx + rx * cs;
        let y0 = cy + ry * ss;
        let x3 = cx + rx * ce;
        let y3 = cy + ry * se;
        out.push([
            (x0 - k * rx * ss) as f32, (y0 + k * ry * cs) as f32,
            (x3 + k * rx * se) as f32, (y3 - k * ry * ce) as f32,
            x3 as f32, y3 as f32,
        ]);
    }
    (p0, out)
}

#[cfg(test)]
mod tests {
    use super::*;

    const Q: f32 = 5400000.0; // 90°

    #[test]
    fn four_quarter_arcs_bbox_equals_ellipse_box() {
        let (cx, cy, rx, ry) = (100.0_f32, 50.0, 30.0, 20.0);
        let (mut minx, mut maxx, mut miny, mut maxy) = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
        for i in 0..4 {
            let (p0, segs) = arc_to_cubics(cx, cy, rx, ry, Q * i as f32, Q);
            assert_eq!(segs.len(), 1);
            let mut pts = vec![p0];
            pts.push([segs[0][4], segs[0][5]]);
            for p in pts {
                minx = minx.min(p[0]); maxx = maxx.max(p[0]);
                miny = miny.min(p[1]); maxy = maxy.max(p[1]);
            }
        }
        assert!((maxx - minx - 2.0 * rx).abs() < 1e-3);
        assert!((maxy - miny - 2.0 * ry).abs() < 1e-3);
    }

    #[test]
    fn bezier_midpoint_lies_on_ellipse() {
        let (cx, cy, rx, ry) = (10.0_f32, 20.0, 40.0, 15.0);
        let (p0, segs) = arc_to_cubics(cx, cy, rx, ry, 0.0, Q);
        let s = segs[0];
        let mx = (p0[0] + 3.0 * s[0] + 3.0 * s[2] + s[4]) / 8.0;
        let my = (p0[1] + 3.0 * s[1] + 3.0 * s[3] + s[5]) / 8.0;
        let v = ((mx - cx) / rx).powi(2) + ((my - cy) / ry).powi(2);
        assert!((v - 1.0).abs() < 1e-3, "v={v}");
    }

    #[test]
    fn negative_sweep_goes_counter_direction() {
        let (_, segs) = arc_to_cubics(0.0, 0.0, 10.0, 10.0, 0.0, -Q);
        assert_eq!(segs.len(), 1);
        assert!(segs[0][4].abs() < 1e-3);
        assert!((segs[0][5] + 10.0).abs() < 1e-3); // 终点 (0,-10)
    }

    #[test]
    fn segment_counts() {
        assert_eq!(arc_to_cubics(0.0, 0.0, 1.0, 1.0, 0.0, 2.0 * Q).1.len(), 2);
        assert_eq!(arc_to_cubics(0.0, 0.0, 1.0, 1.0, 0.0, 3.0 * Q).1.len(), 3);
        assert_eq!(arc_to_cubics(0.0, 0.0, 1.0, 1.0, 0.0, 4.0 * Q).1.len(), 4);
        assert_eq!(arc_to_cubics(0.0, 0.0, 1.0, 1.0, 0.0, 1.0).1.len(), 1);
    }

    #[test]
    fn zero_or_nan_sweep_is_empty() {
        assert!(arc_to_cubics(0.0, 0.0, 1.0, 1.0, 0.0, 0.0).1.is_empty());
        assert!(arc_to_cubics(0.0, 0.0, 1.0, 1.0, 0.0, f32::NAN).1.is_empty());
    }
}
