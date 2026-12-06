//! 图表渲染公共实现：ChartModel → SVG → RGBA/PNG。
//!
//! 此前 Writer(roe-impress/src/chart.rs)、Impress(slide_renderer.rs)、
//! Calc(tile_render_helpers.rs) 各自复制了一份 `match ChartKind` 渲染逻辑，
//! 且三份行为已产生分叉（标题缺省值、系列颜色、gapWidth、字体加载、边框）。
//! 本模块是唯一实现，三处调用方逐步迁移到这里。roe-core 是三者的共同下游，
//! 且已依赖 charts-rs / resvg，不引入新依赖、不产生循环依赖。

use charts_rs::{
    BarChart, HorizontalBarChart, LineChart, PieChart, RadarChart, ScatterChart, Series,
};
use roe_model::impress::{ChartGrouping, ChartKind, ChartModel};

/// Office 2013+ 默认主题 accent1~6，作为系列颜色缺省值（模型里没有显式颜色时使用）。
pub(crate) const OFFICE_PALETTE: [(u8, u8, u8); 6] = [
    (0x5B, 0x9B, 0xD5), // accent1 蓝
    (0xED, 0x7D, 0x31), // accent2 橙
    (0xA5, 0xA5, 0xA5), // accent3 灰
    (0xFF, 0xC0, 0x00), // accent4 金黄
    (0x44, 0x72, 0xC4), // accent5 深蓝
    (0x70, 0xAD, 0x47), // accent6 绿
];

/// 多环环形图的中心孔系数。Word 的 holeSize 对单环是"中心孔占外径的比例"；
/// 多环时若照搬会让每环只剩 (1-hole)/n 的厚度而过细，按经验缩小孔径为此系数倍。
/// 数值需对照 Word 实际渲染调整。
const MULTI_RING_HOLE_FACTOR: f32 = 0.7;
/// 多环环形图中心孔占外径的上限，保证每环仍有可见厚度。
const MULTI_RING_HOLE_MAX: f32 = 0.8;

/// 扇区描边色：模型里有就用（Word 为 lt1 白色分隔线），没有则不描边（旧文档/Calc 行为不变）。
// ROE-FIX(unified-fonts): 普通图字号与统计图同口径(标题16不加粗,图例/刻度11)
macro_rules! apply_unified_fonts {
    ($c:expr) => {
        $c.title.font.size = 16.0;
        $c.title.font.weight = None;
        $c.legend.font.size = 11.0;
        $c.x_axis.font.size = 11.0;
        for cfg in $c.y_axis_configs.iter_mut() {
            cfg.font.size = 11.0;
        }
    };
}

fn slice_border_color(model: &ChartModel) -> Option<charts_rs::Color> {
    model
        .slice_border_color
        .map(|c| charts_rs::Color { r: c.r, g: c.g, b: c.b, a: c.a })
}

/// 左/右竖排图例垂直居中:charts-rs 竖排图例从标题下沿起排,这里用 legend.margin.top 下移。
/// 基准为实测(SVG)的图例首项色块 y:有标题 45;无标题 10(实测,即图上边距)。每项间距 19,色块高 10。
const LEGEND_TOP_WITH_TITLE: f32 = 45.0;
const LEGEND_TOP_NO_TITLE: f32 = 10.0;
fn legend_vcenter_margin(model: &ChartModel, h: f32) -> Option<charts_rs::Box> {
    use roe_model::impress::LegendPos as L;
    if !model.show_legend || !matches!(model.legend_pos, Some(L::Left) | Some(L::Right)) {
        return None;
    }
    let n = if matches!(model.kind, ChartKind::Pie | ChartKind::Doughnut) {
        model.x_labels.len()
    } else {
        model.series.len()
    };
    if n == 0 { return None; }
    let vis = (n as f32 - 1.0) * 19.0 + 10.0;
    let has_title = model.title.as_deref().map_or(false, |t| !t.is_empty());
    let base = if has_title { LEGEND_TOP_WITH_TITLE } else { LEGEND_TOP_NO_TITLE };
    let top = ((h - vis) / 2.0 - base).max(0.0);
    Some(charts_rs::Box { top, ..Default::default() })
}

/// ChartModel.legend_pos -> charts-rs legend.position。
/// None 保持不设(顶部默认);注意 Position::default() 是 Left,不能用 unwrap_or_default。
fn legend_position(p: Option<roe_model::impress::LegendPos>) -> Option<charts_rs::Position> {
    use roe_model::impress::LegendPos as L;
    p.map(|v| match v {
        L::Top => charts_rs::Position::Top,
        L::Bottom => charts_rs::Position::Bottom,
        L::Left => charts_rs::Position::Left,
        L::Right => charts_rs::Position::Right,
    })
}

/// ChartModel → SVG 字符串。width/height 为目标像素尺寸。
pub fn chart_model_to_svg(model: &ChartModel, width: u32, height: u32) -> Option<String> {
    // 百分比堆积：charts-rs 没有百分比模式，这里按 x 位置把各系列归一化为占比(0~100)。
    let stacked = model.grouping != ChartGrouping::Standard
        && matches!(
            model.kind,
            ChartKind::Bar | ChartKind::HorizontalBar | ChartKind::Line | ChartKind::Area
        );
    let percent = stacked && model.grouping == ChartGrouping::PercentStacked;
    let col_sum = |i: usize| -> f64 {
        model.series.iter().map(|s| s.data.get(i).copied().unwrap_or(0.0)).sum()
    };
    // Word/OOXML 饼图语义：只画第一个 series，其每个数据点是一个扇区，图例显示类目名。
    // charts-rs 是"每个 Series 一个扇区"，所以把第一个 series 展开成多个 Series。
    // 仅当第一个 series 有多个数据点时才展开；每 series 一个数据点（Calc 旧语义）保持原样。
    // 多环环形图：Doughnut 且有多个 series，每个 series 都有多个数据点 -> 每个 series 一环。
    if matches!(model.kind, ChartKind::Doughnut)
        && model.series.len() > 1
        && model.series.iter().all(|s| s.data.len() > 1)
    {
        return chart_model_doughnut_rings_to_svg(model, width, height);
    }

    let pie_expand = matches!(model.kind, ChartKind::Pie | ChartKind::Doughnut)
        && model.series.first().map(|s| s.data.len() > 1).unwrap_or(false);
    let pie_slice_count = model.series.first().map(|s| s.data.len()).unwrap_or(0);
    if pie_expand {
        let first = &model.series[0];
        let slices: Vec<Series> = first
            .data
            .iter()
            .enumerate()
            .map(|(i, &v)| {
                let name = model
                    .x_labels
                    .get(i)
                    .filter(|l| !l.is_empty())
                    .cloned()
                    .unwrap_or_else(|| format!("{}", i + 1));
                Series::new(name, vec![v as f32])
            })
            .collect();
        return chart_model_pie_to_svg(model, slices, pie_slice_count, width, height);
    }

    let series: Vec<Series> = model
        .series
        .iter()
        .map(|s| {
            let data: Vec<f32> = s
                .data
                .iter()
                .enumerate()
                .map(|(i, &v)| {
                    if percent {
                        let t = col_sum(i);
                        if t.abs() > f64::EPSILON { (v / t * 100.0) as f32 } else { 0.0 }
                    } else {
                        v as f32
                    }
                })
                .collect();
            let mut ser = Series::new(s.name.clone(), data);
            // 数据标签：百分比堆积的数据已被归一化，显示的不是原值，故不开
            ser.label_show = model.data_labels.show_val && !percent;
            // 趋势线：charts-rs 2.3 无等价实现，不画（模型 trendline 字段保留）
            // 组合图：柱形图里属于 lineChart 的系列按折线画，且不参与堆积
            let combo_line = s.as_line && matches!(model.kind, ChartKind::Bar);
            if combo_line {
                ser.category = Some(charts_rs::SeriesCategory::Line);
            }
            if stacked && !combo_line {
                ser.stack = Some("stack".to_string());
            }
            if let Some(c) = s.color {
                ser.colors = Some(vec![
                    Some(charts_rs::Color { r: c.r, g: c.g, b: c.b, a: c.a });
                    s.data.len()
                ]);
            }
            // ROE-FIX(scatter-x): 库的散点图按 [x,y,x,y,...] 交替取数，
            // 文档里 X 为文字或缺失时，X 取 1 起的序号（与 Word/WPS 一致）
            if matches!(model.kind, ChartKind::Scatter) {
                let ys = std::mem::take(&mut ser.data);
                let bubble_mode = model.series.iter().all(|t| t.sizes.as_ref().map_or(false, |z| z.len() >= t.data.len()));
                ser.data = ys
                    .into_iter()
                    .enumerate()
                    .flat_map(|(i, y)| {
                        let x = s.x_values.as_ref().and_then(|xs| xs.get(i)).map(|&v| v as f32).unwrap_or((i + 1) as f32);
                        match s.sizes.as_ref().and_then(|z| z.get(i)) {
                            Some(&z) if bubble_mode => vec![Some(x), y, Some(z as f32)],
                            _ => vec![Some(x), y],
                        }
                    })
                    .collect();
            }
            ser
        })
        .collect();

    // 图例取色读的是图表级 series_colors（不是逐点的 Series.colors），
    // 必须同步写入，否则图例颜色与图形颜色不一致。
    // 模型里没有显式颜色的系列，按序号取 Office 调色板兜底。
    let series_colors: Vec<charts_rs::Color> = model
        .series
        .iter()
        .enumerate()
        .map(|(i, s)| match s.color {
            Some(c) => charts_rs::Color { r: c.r, g: c.g, b: c.b, a: c.a },
            None => {
                let (r, g, b) = OFFICE_PALETTE[i % OFFICE_PALETTE.len()];
                charts_rs::Color { r, g, b, a: 255 }
            }
        })
        .collect();

    let grid_width = if model.show_grid { 1.0 } else { 0.0 };
    let w = width as f32;
    let h = height as f32;

    // 各图表类型共用的公共字段设置
    macro_rules! apply_common {
        ($c:expr) => {
            if let Some(t) = &model.title {
                $c.title.text = t.clone();
            }
            $c.width = w;
            $c.height = h;
            $c.legend.show = Some(model.show_legend);
            $c.legend.category = charts_rs::LegendCategory::Square;
            $c.legend.position = legend_position(model.legend_pos);
            $c.legend.margin = legend_vcenter_margin(model, h);
            apply_unified_fonts!($c);
            $c.grid.stroke_width = grid_width;
            $c.series.colors = series_colors.clone();
        };
    }

    // 坐标轴标题（竖直柱/折线/面积/散点；条形图轴向相反，暂不传）
    // ROE-FIX(percent-axis): 百分比堆积图 Y 轴固定 0%~100%，每 10% 一档
    macro_rules! apply_percent_axis {
        ($c:expr) => {
            if percent {
                if let Some(cfg) = $c.y_axis_configs.first_mut() {
                    cfg.min = Some(0.0);
                    cfg.max = Some(100.0);
                    cfg.split_number = 10;
                    cfg.formatter = Some("{c}%".to_string());
                }
            } else if let Some((mx, n)) = model_data_max(model, stacked).and_then(nice_axis) {
                if let Some(cfg) = $c.y_axis_configs.first_mut() {
                    cfg.min = Some(0.0);
                    cfg.max = Some(mx);
                    cfg.split_number = n;
                }
            }
        };
    }

    macro_rules! apply_axis_titles {
        ($c:expr) => {
            $c.x_axis.title = model.x_axis_label.clone();
            if let Some(cfg) = $c.y_axis_configs.first_mut() {
                cfg.title = Some(model.y_axis_label.clone()).filter(|t| !t.is_empty());
            }
        };
    }

    let svg = match model.kind {
        ChartKind::Bar => {
            let mut c = BarChart::new(series, model.x_labels.clone());
            apply_common!(c);
            apply_axis_titles!(c);
            // Word dLblPos=ctr：标签居中于柱段（堆积图默认如此）
            if model.data_labels.position == roe_model::impress::DataLabelPos::Center {
                c.series_label_position = Some(charts_rs::Position::Inside);
            }
            // Word/PPTX 的 gapWidth 以【单根柱宽】为基准，charts-rs 的 bar_chart_margin_pct
            // 以【簇宽】为基准，需换算：pct = gapWidth / (n + (n-1)*s)，
            // 其中 n 为簇内柱数，s 为柱间距占柱宽的比例（overlap 为负时 = -overlap/100）。
            // 堆积图所有系列叠成一根柱，等价于簇内只有 1 根柱。
            // 组合图：折线系列不占柱位，n 只数柱系列。
            let combo = model.series.iter().any(|s| s.as_line);
            let bar_n = model.series.iter().filter(|s| !s.as_line).count().max(1) as f32;
            let n = if stacked { 1.0 } else { bar_n };
            let s = if stacked {
                0.0
            } else {
                model.overlap_pct.map(|o| (-o).max(0.0) / 100.0).unwrap_or(0.0)
            };
            // 组合图文档未写 gapWidth 时，Word 默认 150
            c.bar_margin_pct = model
                .gap_width_pct
                .or(Some(roe_model::impress::DEFAULT_GAP_WIDTH_PCT))
                .map(|g| g / (n + (n - 1.0) * s));
            // 组合图折线加粗（该字段只影响折线，柱形不用）
            if combo {
                c.series.stroke_width = 3.5;
                c.series.symbol = None;
            }
            // overlap 为负 => 簇内柱间有空隙，对应 charts-rs 的 bar_chart_gap_pct（占柱宽百分比）
            c.bar_gap_pct = if stacked {
                None
            } else {
                model.overlap_pct.filter(|o| *o < 0.0).map(|o| -o)
            };
            apply_percent_axis!(c);
            c.svg().ok()?
        }
        ChartKind::HorizontalBar => {
            let mut c = HorizontalBarChart::new(series, model.x_labels.clone());
            apply_common!(c);
            // gapWidth 以单根柱宽为基准：类目高度 = n*柱高 + g*柱高（g = gapWidth/100）。
            // 留白占类目高度的比例 = g / (n + g)；堆积图等价于 n = 1。
            if let Some(gw) = Some(model.gap_width_pct.unwrap_or(roe_model::impress::DEFAULT_GAP_WIDTH_PCT)) {
                let g = gw / 100.0;
                let n = if stacked { 1.0 } else { model.series.len().max(1) as f32 };
                c.bar_margin_pct = Some(g / (n + g));
            }
            apply_percent_axis!(c);
            c.svg().ok()?
        }
        ChartKind::Line => {
            let mut c = LineChart::new(series, model.x_labels.clone());
            apply_common!(c);
            apply_axis_titles!(c);
            c.series.stroke_width = 3.5;
            c.series.symbol = None;
            apply_percent_axis!(c);
            c.svg().ok()?
        }
        ChartKind::Area => {
            let mut c = LineChart::new(series, model.x_labels.clone());
            apply_common!(c);
            apply_axis_titles!(c);
            c.series.fill = true;
            c.series.symbol = None;
            c.x_axis.boundary_gap = Some(false);
            apply_percent_axis!(c);
            c.svg().ok()?
        }
        ChartKind::Pie => {
            let mut c = PieChart::new(series);
            apply_common!(c);
            // charts-rs 默认 rose_type=true、inner_radius=40，普通饼图需显式关闭
            c.rose_type = Some(false);
            c.border_radius = Some(0.0);
            c.slice_stroke_color = slice_border_color(model);
            c.inner_radius = 0.0;
            c.svg().ok()?
        }
        ChartKind::Doughnut => {
            let mut c = PieChart::new(series);
            apply_common!(c);
            c.rose_type = Some(false);
            c.border_radius = Some(0.0);
            c.slice_stroke_color = slice_border_color(model);
            // 复现 charts-rs 内部实际半径公式，使内圈按比例落在真实半径上
            let rd = w.min(h) * 0.8;
            let r = (rd / 2.0).min(150.0);
            c.radius = r;
            c.inner_radius = r * 0.6;
            c.svg().ok()?
        }
        ChartKind::Scatter => {
            let mut c = ScatterChart::new(series);
            apply_common!(c);
            c.x_axis_config.font.size = 11.0;
            apply_axis_titles!(c);
            c.series_symbols = model
                .series
                .iter()
                .map(|_| charts_rs::Symbol::Circle(0.0, None))
                .collect();
            // ROE-FIX(scatter-xmax): X 轴范围 0~点数+1,整数刻度,与 Word/WPS 一致
            let scatter_pts = model.series.iter().map(|s| s.data.len()).max().unwrap_or(0);
            let is_bubble_chart = !model.series.is_empty() && model.series.iter().all(|t| t.sizes.as_ref().map_or(false, |z| z.len() >= t.data.len()));
            let scatter_real_x: Option<(f32, f32, usize)> = {
                let xs: Vec<f32> = model.series.iter().filter_map(|s| s.x_values.as_ref()).flatten().map(|&v| v as f32).collect();
                if xs.is_empty() { None } else {
                    let minx = xs.iter().cloned().fold(f32::INFINITY, f32::min);
                    let maxx = xs.iter().cloned().fold(f32::NEG_INFINITY, f32::max);
                    let span = (maxx - minx).max(maxx.abs().max(1.0) * 0.1);
                    let raw = span / 6.0;
                    let mag = 10f32.powf(raw.log10().floor());
                    let norm = raw / mag;
                    let step = mag * if norm <= 1.0 { 1.0 } else if norm <= 2.0 { 2.0 } else if norm <= 5.0 { 5.0 } else { 10.0 };
                    let lo = if minx >= 0.0 && minx <= span { 0.0 } else { (minx / step).floor() * step };
                    let mut hi = (maxx / step).ceil() * step;
                    if hi <= lo { hi = lo + step; }
                    // 气泡图:最大 X 落在末刻度上时圆心会压边被裁,多留一格
                    if is_bubble_chart && hi - maxx < step * 0.5 { hi += step; }
                    Some((lo, hi, (((hi - lo) / step).round() as usize).max(1)))
                }
            };
            if !model.series.is_empty() && model.series.iter().all(|t| t.sizes.as_ref().map_or(false, |z| z.len() >= t.data.len())) {
                c.bubble = true;
                let all_sz: Vec<f64> = model.series.iter().filter_map(|t| t.sizes.as_ref()).flatten().copied().filter(|v| *v > 0.0).collect();
                if let (Some(mx), Some(mn)) = (
                    all_sz.iter().cloned().fold(None, |a: Option<f64>, v| Some(a.map_or(v, |x| x.max(v)))),
                    all_sz.iter().cloned().fold(None, |a: Option<f64>, v| Some(a.map_or(v, |x| x.min(v)))),
                ) {
                    let max_r = (h * 0.065).clamp(10.0, 36.0);
                    let min_r = (max_r * ((mn / mx).sqrt() as f32)).max(3.0);
                    c.bubble_max_size = max_r;
                    c.bubble_min_size = min_r.min(max_r);
                }
            }
            if let Some((lo, hi, n)) = scatter_real_x {
                c.x_axis_config.min = Some(lo);
                c.x_axis_config.max = Some(hi);
                c.x_axis_config.split_number = n;
            } else if scatter_pts > 0 {
                c.x_axis_config.min = Some(0.0);
                c.x_axis_config.max = Some((scatter_pts + 1) as f32);
                c.x_axis_config.split_number = scatter_pts + 1;
            }
            apply_percent_axis!(c);
            c.svg().ok()?
        }
        ChartKind::Stock => {
            if model.series.len() == 4 {
                // OOXML 顺序 开/高/低/收 -> charts-rs 每日 [开, 收, 低, 高]
                let days = model.series.iter().map(|s| s.data.len()).min().unwrap_or(0);
                let mut flat: Vec<f32> = Vec::with_capacity(days * 4);
                for i in 0..days {
                    let (o, hi, lo, cl) = (
                        model.series[0].data[i],
                        model.series[1].data[i],
                        model.series[2].data[i],
                        model.series[3].data[i],
                    );
                    flat.extend([o as f32, cl as f32, lo as f32, hi as f32]);
                }
                let mut c = charts_rs::CandlestickChart::new(
                    vec![Series::new(String::new(), flat)],
                    model.x_labels.clone(),
                );
                apply_common!(c);
                c.legend.show = Some(false);
                c.x_axis.title = model.x_axis_label.clone();
                c.candlestick_up_color = charts_rs::Color { r: 0xA9, g: 0xC4, b: 0xEB, a: 255 };
                c.candlestick_up_border_color = charts_rs::Color { r: 0x44, g: 0x72, b: 0xC4, a: 255 };
                c.candlestick_down_color = charts_rs::Color { r: 0x44, g: 0x72, b: 0xC4, a: 255 };
                c.candlestick_down_border_color = charts_rs::Color { r: 0x44, g: 0x72, b: 0xC4, a: 255 };
                c.svg().ok()?
            } else {
                // 非 OHLC 四系列(HLC/VOHLC 等)暂降级为折线
                let mut c = LineChart::new(series, model.x_labels.clone());
                apply_common!(c);
                apply_axis_titles!(c);
                c.svg().ok()?
            }
        }
        ChartKind::Radar => {
            let radar_data_max = model
                .series
                .iter()
                .flat_map(|s| s.data.iter().copied())
                .fold(0.0_f64, f64::max);
            let radar_max = ((radar_data_max / 5.0).ceil() * 5.0).max(5.0) as f32;
            let mut c = RadarChart::new(
                series,
                model
                    .x_labels
                    .iter()
                    .map(|s| charts_rs::RadarIndicator { name: s.clone(), min: 0.0, max: radar_max })
                    .collect(),
            );
            apply_common!(c);
            c.svg().ok()?
        }
    };
    Some(svg)
}

// ROE-FIX(nice-axis): Word/Excel 风格刻度——步长取 1/2/5×10^k,分段不超过 10,留约 5% 余量
pub(crate) fn nice_axis(data_max: f64) -> Option<(f32, usize)> {
    if !data_max.is_finite() || data_max <= 0.0 {
        return None;
    }
    let top = data_max * 1.05;
    let base = top.log10().floor() as i32 - 2;
    for e in base..(base + 6) {
        for m in [1.0_f64, 2.0, 5.0] {
            let step = m * 10f64.powi(e);
            let n = (top / step).ceil() as usize;
            if (1..=10).contains(&n) {
                return Some(((step * n as f64) as f32, n));
            }
        }
    }
    None
}

/// 主 Y 轴数据最大值;堆积图取各类目叠加和;含负数返回 None(保持库的原行为)
fn model_data_max(model: &ChartModel, stacked: bool) -> Option<f64> {
    if model.series.iter().any(|s| s.data.iter().any(|v| *v < 0.0)) {
        return None;
    }
    let len = model.series.iter().map(|s| s.data.len()).max().unwrap_or(0);
    let mut mx = 0.0_f64;
    for s in model.series.iter().filter(|s| s.as_line || !stacked) {
        for v in &s.data {
            mx = mx.max(*v);
        }
    }
    if stacked {
        for i in 0..len {
            let sum: f64 = model
                .series
                .iter()
                .filter(|s| !s.as_line)
                .map(|s| s.data.get(i).copied().unwrap_or(0.0))
                .sum();
            mx = mx.max(sum);
        }
    }
    Some(mx)
}

/// 多环环形图：每个 series 一环（最内环 = 第一个 series），各环按同一套类目名/颜色切分。
fn chart_model_doughnut_rings_to_svg(model: &ChartModel, width: u32, height: u32) -> Option<String> {
    let slice_count = model.series.iter().map(|s| s.data.len()).max().unwrap_or(0);
    let make_ring = |data: &Vec<f64>| -> Vec<Series> {
        (0..slice_count)
            .map(|i| {
                let name = model
                    .x_labels
                    .get(i)
                    .filter(|l| !l.is_empty())
                    .cloned()
                    .unwrap_or_else(|| format!("{}", i + 1));
                Series::new(name, vec![data.get(i).copied().unwrap_or(0.0) as f32])
            })
            .collect()
    };
    let ring_count = model.series.len();
    let all_slices: Vec<Series> = model
        .series
        .iter()
        .enumerate()
        .flat_map(|(k, s)| {
            let mut ring = make_ring(&s.data);
            for it in ring.iter_mut() {
                it.ring = k;
            }
            ring
        })
        .collect();

    let series_colors: Vec<charts_rs::Color> = (0..slice_count)
        .map(|i| {
            let (r, g, b) = OFFICE_PALETTE[i % OFFICE_PALETTE.len()];
            charts_rs::Color { r, g, b, a: 255 }
        })
        .collect();
    let w = width as f32;
    let h = height as f32;

    let mut c = PieChart::new(all_slices);
    if let Some(t) = &model.title {
        c.title.text = t.clone();
    }
    c.width = w;
    c.height = h;
    c.legend.show = Some(model.show_legend);
    c.legend.category = charts_rs::LegendCategory::Square;
    c.legend.position = legend_position(model.legend_pos);
    c.legend.margin = legend_vcenter_margin(model, h);
    apply_unified_fonts!(c);
    c.series.colors = (0..slice_count * ring_count)
        .map(|i| series_colors[i % slice_count.max(1)])
        .collect();
    c.rose_type = Some(false);
    c.border_radius = Some(0.0);
    c.slice_stroke_color = slice_border_color(model);
    // 与单环一致：复现 charts-rs 内部半径公式，内圈按比例留出中心空洞
    let rd = w.min(h) * 0.8;
    let r = (rd / 2.0).min(150.0);
    c.radius = r;
    let hole = model
        .hole_size_pct
        .map(|h| (h / 100.0) * MULTI_RING_HOLE_FACTOR)
        .unwrap_or(0.35)
        .clamp(0.0, MULTI_RING_HOLE_MAX);
    c.inner_radius = r * hole;
    c.ring_gap = Some(0.0);
    c.min_show_label_angle = 361.0;
    c.svg().ok()
}

/// Word 语义饼图/环形图：slices 已是"每扇区一个 Series"。扇区颜色按序号取 Office 调色板。
fn chart_model_pie_to_svg(
    model: &ChartModel,
    slices: Vec<Series>,
    slice_count: usize,
    width: u32,
    height: u32,
) -> Option<String> {
    let series_colors: Vec<charts_rs::Color> = (0..slice_count)
        .map(|i| {
            let (r, g, b) = OFFICE_PALETTE[i % OFFICE_PALETTE.len()];
            charts_rs::Color { r, g, b, a: 255 }
        })
        .collect();
    let w = width as f32;
    let h = height as f32;
    let grid_width = if model.show_grid { 1.0 } else { 0.0 };

    macro_rules! apply_pie_common {
        ($c:expr) => {
            // Word 饼图/环形图标签只显示数值
            if model.data_labels.show_val {
                $c.series.label.formatter = "{c}".to_string();
            }
            // 文档明确写了 dLbls 却不显示数值（如 Word 里没有标签的饼图）：隐藏标签
            if model.data_labels.explicit && !model.data_labels.show_val {
                $c.min_show_label_angle = 361.0;
            }
            if let Some(t) = &model.title {
                $c.title.text = t.clone();
            }
            $c.width = w;
            $c.height = h;
            $c.legend.show = Some(model.show_legend);
            $c.legend.category = charts_rs::LegendCategory::Square;
            $c.legend.position = legend_position(model.legend_pos);
            $c.legend.margin = legend_vcenter_margin(model, h);
            apply_unified_fonts!($c);
            $c.grid.stroke_width = grid_width;
            $c.series.colors = series_colors.clone();
        };
    }

    let svg = match model.kind {
        ChartKind::Doughnut => {
            let mut c = PieChart::new(slices);
            apply_pie_common!(c);
            c.rose_type = Some(false);
            c.border_radius = Some(0.0);
            c.slice_stroke_color = slice_border_color(model);
            let rd = w.min(h) * 0.8;
            let r = (rd / 2.0).min(150.0);
            c.radius = r;
            // Word 的 holeSize 是中心孔占外径的百分比；缺省沿用 60%
            c.inner_radius = r * model.hole_size_pct.map(|h| h / 100.0).unwrap_or(roe_model::impress::DEFAULT_HOLE_SIZE_PCT / 100.0).clamp(0.0, 0.95);
            c.svg().ok()?
        }
        _ => {
            let mut c = PieChart::new(slices);
            apply_pie_common!(c);
            c.rose_type = Some(false);
            c.border_radius = Some(0.0);
            c.slice_stroke_color = slice_border_color(model);
            c.inner_radius = 0.0;
            c.svg().ok()?
        }
    };
    Some(svg)
}

/// SVG → 像素缓冲（tiny-skia Pixmap）。带系统字体加载。
/// resvg 的 usvg::Options::default() 的 fontdb 是空库，找不到字体的 <text>
/// 会被静默跳过（图例/刻度/标题文字全部消失），所以必须显式加载系统字体。
/// charts-rs 生成的 SVG 硬编码 font-family="Roboto"，多数环境没有，
/// 故把 serif 通用族指向 Noto Sans CJK SC 作为回退。
pub fn svg_to_pixmap(svg: &str, width: u32, height: u32) -> Option<resvg::tiny_skia::Pixmap> {
    let opt = make_chart_opt();
    let tree = resvg::usvg::Tree::from_str(&chart_svg_prepare(svg), &opt).ok()?;
    let mut pixmap = resvg::tiny_skia::Pixmap::new(width, height)?;
    resvg::render(&tree, resvg::tiny_skia::Transform::identity(), &mut pixmap.as_mut());
    Some(pixmap)
}

static CHART_FONT_DB: std::sync::OnceLock<std::sync::Arc<resvg::usvg::fontdb::Database>> = std::sync::OnceLock::new();

/// 图表 SVG 光栅化用的 usvg 选项。系统字体库进程内只扫描一次、全局共享
/// (此前每画一张图都重新 load_system_fonts,约 125ms/图)。
fn make_chart_opt() -> resvg::usvg::Options<'static> {
    let db = CHART_FONT_DB.get_or_init(|| {
        let mut d = resvg::usvg::fontdb::Database::new();
        d.load_system_fonts();
        d.set_serif_family("Noto Sans CJK SC");
        std::sync::Arc::new(d)
    });
    let mut opt = resvg::usvg::Options::default();
    opt.fontdb = db.clone();
    opt
}

// ROE-MOD(v367): 纯 ASCII 的 <text> 改用小西文字体,含中文的保持 serif(=Noto Sans CJK SC)。
// 原因:serif 指向大 CJK 字体时,每个文字解析都慢;含中文文字外观不变。ROE_CHART_NO_LATIN=1 关闭,用于对照。
static CHART_LATIN: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();

fn chart_latin_family() -> Option<&'static str> {
    CHART_LATIN.get_or_init(|| {
        let opt = make_chart_opt();
        for f in ["DejaVu Sans", "Liberation Sans", "Segoe UI", "Arial", "Helvetica"] {
            if opt.fontdb.faces().any(|fi| fi.families.iter().any(|(n, _)| n == f)) {
                return Some(f.to_string());
            }
        }
        None
    }).as_deref()
}

/// ROE-MOD(v369): 西文字体能覆盖的字符(ASCII、拉丁扩展、常用标点、欧元符号)。
/// 含这个范围之外字符(如中文)的文字不换字体,保持旧行为。
fn chart_latin_ok(c: char) -> bool {
    let u = c as u32;
    c.is_ascii() || (u >= 0xA0 && u <= 0x24F) || (u >= 0x2010 && u <= 0x2027)
        || (u >= 0x2030 && u <= 0x205E) || u == 0x20AC
}

// ROE-MOD(v369): 【禁止依赖 Roboto 字体】
// charts-rs(vendor,自带 Roboto.ttf 做排版)和 chart_pivot_buttons.rs 手写的 SVG 都写 font-family="Roboto",
// 系统里通常没有(Win/Mac 也没有),usvg 解析时逐字符找回退字体:普通图解析 SVG 约 700ms,
// 换成系统西文字体(DejaVu Sans 等)后约 130ms(探针 probe_v367_pivot2,折叠后第一次渲染 804ms -> 237ms)。
// 本函数把 font-family="serif" 和 font-family="Roboto" 两种写法都换成 chart_latin_family();
// 含西文字体覆盖不到的字符(如中文)的 <text> 保持原样。以后新增手写 SVG 一律不要写 Roboto。
// 警告:这是字符串精确匹配。升级 charts-rs 后若上游改了写法(单引号、style 属性、字体列表),
// 替换会静默失效、速度退回约 800ms。升级后必须用 probe_v367_pivot2 复测折叠后第一次渲染耗时
// (应约 240ms,不是 800ms)。ROE_CHART_NO_LATIN=1 可关闭本替换用于对照。
fn chart_svg_prepare(svg: &str) -> std::borrow::Cow<'_, str> {
    static NO_LATIN: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *NO_LATIN.get_or_init(|| std::env::var("ROE_CHART_NO_LATIN").is_ok()) { return std::borrow::Cow::Borrowed(svg); }
    let Some(fam) = chart_latin_family() else { return std::borrow::Cow::Borrowed(svg); };
    const KEYS: [&str; 2] = ["font-family=\"serif\"", "font-family=\"Roboto\""]; // ROE-MOD(v369): 普通图/按钮文字写的是 Roboto
    if !KEYS.iter().any(|k| svg.contains(k)) { return std::borrow::Cow::Borrowed(svg); }
    let rep = format!("font-family=\"{}\"", fam);
    let mut out = String::with_capacity(svg.len() + 64);
    let mut rest = svg;
    while let Some(i) = rest.find("<text") {
        let Some(j) = rest[i..].find("</text>") else { break; };
        let seg = &rest[i..i + j + 7];
        out.push_str(&rest[..i]);
        if seg.chars().all(chart_latin_ok) { let mut t = seg.to_string(); for k in KEYS { t = t.replace(k, &rep); } out.push_str(&t); } else { out.push_str(seg); }
        rest = &rest[i + j + 7..];
    }
    out.push_str(rest);
    std::borrow::Cow::Owned(out)
}

/// 图表外边框：charts-rs 没有"整图外框"概念，手动描边。border_width<=0 不画。
pub fn draw_chart_border(
    pixmap: &mut resvg::tiny_skia::Pixmap,
    width: u32,
    height: u32,
    model: &ChartModel,
) {
    if model.border_width <= 0.0 {
        return;
    }
    let bw = model.border_width;
    let half = bw / 2.0;
    if let Some(rect) =
        resvg::tiny_skia::Rect::from_ltrb(half, half, width as f32 - half, height as f32 - half)
    {
        let path = resvg::tiny_skia::PathBuilder::from_rect(rect);
        let bc = model.border_color;
        let mut paint = resvg::tiny_skia::Paint::default();
        paint.set_color_rgba8(bc.r, bc.g, bc.b, bc.a);
        paint.anti_alias = true;
        let stroke = resvg::tiny_skia::Stroke { width: bw, ..Default::default() };
        pixmap.stroke_path(
            &path,
            &paint,
            &stroke,
            resvg::tiny_skia::Transform::identity(),
            None,
        );
    }
}

/// SVG → 指定像素尺寸的 pixmap:按 SVG 自身尺寸缩放铺满(矢量放大,字号/线宽随之放大)。
pub fn svg_to_pixmap_fit(svg: &str, width: u32, height: u32) -> Option<resvg::tiny_skia::Pixmap> {
    let opt = make_chart_opt();
    let tree = resvg::usvg::Tree::from_str(&chart_svg_prepare(svg), &opt).ok()?;
    let sz = tree.size();
    if sz.width() <= 0.0 || sz.height() <= 0.0 { return None; }
    let sx = width as f32 / sz.width();
    let sy = height as f32 / sz.height();
    let mut pixmap = resvg::tiny_skia::Pixmap::new(width, height)?;
    resvg::render(&tree, resvg::tiny_skia::Transform::from_scale(sx, sy), &mut pixmap.as_mut());
    Some(pixmap)
}

/// 与统计图同口径:布局按"点"(逻辑px)生成 SVG,再整体放大 scale 倍到 width x height 物理像素。
/// scale≈1 时等同 render_chart_to_rgba。
pub fn render_chart_to_rgba_scaled(model: &ChartModel, width: u32, height: u32, scale: f32) -> Option<Vec<u8>> {
    let s = if scale > 0.0 { scale } else { 1.0 };
    if (s - 1.0).abs() < 1e-3 {
        return render_chart_to_rgba(model, width, height);
    }
    let lw = ((width as f32 / s).round() as u32).max(1);
    let lh = ((height as f32 / s).round() as u32).max(1);
    let svg = chart_model_to_svg(model, lw, lh)?;
    let mut pixmap = svg_to_pixmap_fit(&svg, width, height)?;
    draw_chart_border(&mut pixmap, width, height, model);
    Some(pixmap.data().to_vec())
}

/// 一站式：ChartModel → 带边框的 RGBA 像素缓冲。
pub fn render_chart_to_rgba(model: &ChartModel, width: u32, height: u32) -> Option<Vec<u8>> {
    let svg = chart_model_to_svg(model, width, height)?;
    let mut pixmap = svg_to_pixmap(&svg, width, height)?;
    draw_chart_border(&mut pixmap, width, height, model);
    Some(pixmap.data().to_vec())
}


#[cfg(test)]
mod fit_tests {
    use super::*;

    #[test]
    fn fit_scales_svg_to_target_size() {
        let svg = r##"<svg xmlns="http://www.w3.org/2000/svg" width="100" height="50" viewBox="0 0 100 50"><rect x="0" y="0" width="100" height="50" fill="#FF0000"/></svg>"##;
        let p = svg_to_pixmap_fit(svg, 200, 100).expect("pixmap");
        assert_eq!((p.width(), p.height()), (200, 100));
        let d = p.data();
        let i = (99 * 200 + 199) * 4; // 右下角:放大后应被填满
        assert_eq!((d[i], d[i + 3]), (255, 255));
        // 对照:identity 渲染同一 SVG,右下角是空的
        let q = svg_to_pixmap(svg, 200, 100).expect("pixmap");
        assert_eq!(q.data()[i + 3], 0);
    }
}


// ===== 图表位图缓存(线程局部)=====
// 键 = 图表种类+id+模型内容(Debug文本)+透视按钮内容+物理宽高+scale;不含滚动位置。
// ROE_NO_CHART_CACHE=1 关闭,用于新旧对比。
thread_local! {
    static CHART_BITMAP_CACHE: std::cell::RefCell<std::collections::HashMap<u64, std::rc::Rc<Vec<u8>>>> =
        std::cell::RefCell::new(std::collections::HashMap::new());
}

pub fn chart_cache_key(kind: u8, id: u64, content: &str, w: u32, h: u32, scale: f32) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut hs = std::collections::hash_map::DefaultHasher::new();
    kind.hash(&mut hs);
    id.hash(&mut hs);
    content.hash(&mut hs);
    w.hash(&mut hs);
    h.hash(&mut hs);
    scale.to_bits().hash(&mut hs);
    hs.finish()
}

pub fn chart_cache_get_or_render<F: FnOnce() -> Option<Vec<u8>>>(key: u64, f: F) -> Option<std::rc::Rc<Vec<u8>>> {
    static NO_CACHE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *NO_CACHE.get_or_init(|| std::env::var("ROE_NO_CHART_CACHE").is_ok()) {
        return f().map(std::rc::Rc::new);
    }
    if let Some(hit) = CHART_BITMAP_CACHE.with(|m| m.borrow().get(&key).cloned()) {
        return Some(hit);
    }
    let v = std::rc::Rc::new(f()?);
    CHART_BITMAP_CACHE.with(|m| {
        let mut m = m.borrow_mut();
        if m.len() >= 16 { m.clear(); }
        m.insert(key, v.clone());
    });
    Some(v)
}
