use std::hint::black_box;
use std::time::{Duration, Instant};
use tiny_skia::{FillRule, Mask, PathBuilder, Rect, Transform};

fn cell_path(i: usize) -> tiny_skia::Path {
    let x = (i % 25) as f32 * 128.0 + 60.0;
    let y = (i / 25) as f32 * 40.0 + 36.0;
    PathBuilder::from_rect(Rect::from_ltrb(x, y, x + 120.0, y + 36.0).unwrap())
}

fn main() {
    let (pw, ph, n) = (3200u32, 1800u32, 900usize);
    for round in 0..3 {
        println!("--- 第 {} 轮", round + 1);

        // A: 现状。每格新建全屏 Mask + 填一个单元格矩形 + 丢弃
        let (mut t_new, mut t_fill) = (Duration::ZERO, Duration::ZERO);
        let ta = Instant::now();
        for i in 0..n {
            let t0 = Instant::now();
            let mut m = Mask::new(pw, ph).unwrap();
            t_new += t0.elapsed();
            let p = cell_path(i);
            let t1 = Instant::now();
            m.fill_path(&p, FillRule::Winding, true, Transform::identity());
            t_fill += t1.elapsed();
            black_box(&m);
        }
        println!("A 每格新建  合计={:?}  其中new={:?} fill_path={:?}", ta.elapsed(), t_new, t_fill);

        // B: 复用 1 张 Mask,每格整张清零 + 填矩形
        let mut m = Mask::new(pw, ph).unwrap();
        let tb = Instant::now();
        for i in 0..n {
            m.data_mut().fill(0);
            let p = cell_path(i);
            m.fill_path(&p, FillRule::Winding, true, Transform::identity());
            black_box(&m);
        }
        println!("B 复用+整张清零  合计={:?}", tb.elapsed());

        // C: 复用 1 张 Mask,不清零,只填矩形(脏区清零方案的下限)
        let tc = Instant::now();
        for i in 0..n {
            let p = cell_path(i);
            m.fill_path(&p, FillRule::Winding, true, Transform::identity());
            black_box(&m);
        }
        println!("C 复用+只填矩形  合计={:?}", tc.elapsed());
    }
}
