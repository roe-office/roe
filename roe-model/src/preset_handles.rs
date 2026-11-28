//! 预设形状调整手柄表(自动生成,勿手改)。来源: OnlyOffice CreateGeometry.js 的 AddHandleXY/AddHandlePolar。
//! 生成脚本: ~/Projects/roe_tools/gen_preset_handles.py

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum HandleKind { Xy, Polar }

/// 字段含义:
/// Xy:    ref_a=gdRefX, min_a/max_a=minX/maxX, ref_b=gdRefY, min_b/max_b=minY/maxY
/// Polar: ref_a=gdRefAng, min_a/max_a=minAng/maxAng, ref_b=gdRefR, min_b/max_b=minR/maxR
/// min/max/pos 为数字字面量或 guide 名(字符串),求值时先 parse::<f64>() 失败再查 ctx。
#[derive(Debug, Clone, Copy)]
pub struct HandleDef {
    pub kind: HandleKind,
    pub ref_a: Option<&'static str>,
    pub min_a: &'static str,
    pub max_a: &'static str,
    pub ref_b: Option<&'static str>,
    pub min_b: &'static str,
    pub max_b: &'static str,
    pub pos_x: &'static str,
    pub pos_y: &'static str,
}

pub fn find_preset_handles(name: &str) -> &'static [HandleDef] {
    match name {
        "accentBorderCallout1" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj2"), min_a: "-2147483647", max_a: "2147483647", ref_b: Some("adj1"), min_b: "-2147483647", max_b: "2147483647", pos_x: "x1", pos_y: "y1" },
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj4"), min_a: "-2147483647", max_a: "2147483647", ref_b: Some("adj3"), min_b: "-2147483647", max_b: "2147483647", pos_x: "x2", pos_y: "y2" },
        ],
        "accentBorderCallout2" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj2"), min_a: "-2147483647", max_a: "2147483647", ref_b: Some("adj1"), min_b: "-2147483647", max_b: "2147483647", pos_x: "x1", pos_y: "y1" },
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj4"), min_a: "-2147483647", max_a: "2147483647", ref_b: Some("adj3"), min_b: "-2147483647", max_b: "2147483647", pos_x: "x2", pos_y: "y2" },
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj6"), min_a: "-2147483647", max_a: "2147483647", ref_b: Some("adj5"), min_b: "-2147483647", max_b: "2147483647", pos_x: "x3", pos_y: "y3" },
        ],
        "accentBorderCallout3" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj2"), min_a: "-2147483647", max_a: "2147483647", ref_b: Some("adj1"), min_b: "-2147483647", max_b: "2147483647", pos_x: "x1", pos_y: "y1" },
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj4"), min_a: "-2147483647", max_a: "2147483647", ref_b: Some("adj3"), min_b: "-2147483647", max_b: "2147483647", pos_x: "x2", pos_y: "y2" },
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj6"), min_a: "-2147483647", max_a: "2147483647", ref_b: Some("adj5"), min_b: "-2147483647", max_b: "2147483647", pos_x: "x3", pos_y: "y3" },
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj8"), min_a: "-2147483647", max_a: "2147483647", ref_b: Some("adj7"), min_b: "-2147483647", max_b: "2147483647", pos_x: "x4", pos_y: "y4" },
        ],
        "accentCallout1" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj2"), min_a: "-2147483647", max_a: "2147483647", ref_b: Some("adj1"), min_b: "-2147483647", max_b: "2147483647", pos_x: "x1", pos_y: "y1" },
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj4"), min_a: "-2147483647", max_a: "2147483647", ref_b: Some("adj3"), min_b: "-2147483647", max_b: "2147483647", pos_x: "x2", pos_y: "y2" },
        ],
        "accentCallout2" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj2"), min_a: "-2147483647", max_a: "2147483647", ref_b: Some("adj1"), min_b: "-2147483647", max_b: "2147483647", pos_x: "x1", pos_y: "y1" },
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj4"), min_a: "-2147483647", max_a: "2147483647", ref_b: Some("adj3"), min_b: "-2147483647", max_b: "2147483647", pos_x: "x2", pos_y: "y2" },
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj6"), min_a: "-2147483647", max_a: "2147483647", ref_b: Some("adj5"), min_b: "-2147483647", max_b: "2147483647", pos_x: "x3", pos_y: "y3" },
        ],
        "accentCallout3" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj2"), min_a: "-2147483647", max_a: "2147483647", ref_b: Some("adj1"), min_b: "-2147483647", max_b: "2147483647", pos_x: "x1", pos_y: "y1" },
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj4"), min_a: "-2147483647", max_a: "2147483647", ref_b: Some("adj3"), min_b: "-2147483647", max_b: "2147483647", pos_x: "x2", pos_y: "y2" },
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj6"), min_a: "-2147483647", max_a: "2147483647", ref_b: Some("adj5"), min_b: "-2147483647", max_b: "2147483647", pos_x: "x3", pos_y: "y3" },
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj8"), min_a: "-2147483647", max_a: "2147483647", ref_b: Some("adj7"), min_b: "-2147483647", max_b: "2147483647", pos_x: "x4", pos_y: "y4" },
        ],
        "arc" => &[
            HandleDef { kind: HandleKind::Polar, ref_a: Some("adj1"), min_a: "0", max_a: "21599999", ref_b: None, min_b: "0", max_b: "0", pos_x: "x1", pos_y: "y1" },
            HandleDef { kind: HandleKind::Polar, ref_a: Some("adj2"), min_a: "0", max_a: "21599999", ref_b: None, min_b: "0", max_b: "0", pos_x: "x2", pos_y: "y2" },
        ],
        "bentArrow" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj1"), min_a: "0", max_a: "maxAdj1", ref_b: None, min_b: "0", max_b: "0", pos_x: "th", pos_y: "b" },
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj2"), min_b: "0", max_b: "50000", pos_x: "r", pos_y: "y4" },
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj3"), min_a: "0", max_a: "50000", ref_b: None, min_b: "0", max_b: "0", pos_x: "x4", pos_y: "t" },
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj4"), min_a: "0", max_a: "maxAdj4", ref_b: None, min_b: "0", max_b: "0", pos_x: "bd", pos_y: "t" },
        ],
        "bentConnector3" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj1"), min_a: "-2147483647", max_a: "2147483647", ref_b: None, min_b: "0", max_b: "0", pos_x: "x1", pos_y: "vc" },
        ],
        "bentConnector4" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj1"), min_a: "-2147483647", max_a: "2147483647", ref_b: None, min_b: "0", max_b: "0", pos_x: "x1", pos_y: "y1" },
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj2"), min_b: "-2147483647", max_b: "2147483647", pos_x: "x2", pos_y: "y2" },
        ],
        "bentConnector5" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj1"), min_a: "-2147483647", max_a: "2147483647", ref_b: None, min_b: "0", max_b: "0", pos_x: "x1", pos_y: "y1" },
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj2"), min_b: "-2147483647", max_b: "2147483647", pos_x: "x2", pos_y: "y2" },
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj3"), min_a: "-2147483647", max_a: "2147483647", ref_b: None, min_b: "0", max_b: "0", pos_x: "x3", pos_y: "y3" },
        ],
        "bentUpArrow" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj1"), min_b: "0", max_b: "50000", pos_x: "l", pos_y: "y2" },
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj2"), min_a: "0", max_a: "50000", ref_b: None, min_b: "0", max_b: "0", pos_x: "x1", pos_y: "t" },
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj3"), min_b: "0", max_b: "50000", pos_x: "x2", pos_y: "y1" },
        ],
        "bevel" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj"), min_a: "0", max_a: "50000", ref_b: None, min_b: "0", max_b: "0", pos_x: "x1", pos_y: "t" },
        ],
        "blockArc" => &[
            HandleDef { kind: HandleKind::Polar, ref_a: Some("adj1"), min_a: "0", max_a: "21599999", ref_b: None, min_b: "0", max_b: "0", pos_x: "x1", pos_y: "y1" },
            HandleDef { kind: HandleKind::Polar, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj3"), min_b: "0", max_b: "50000", pos_x: "x2", pos_y: "y2" },
        ],
        "borderCallout1" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj2"), min_a: "-2147483647", max_a: "2147483647", ref_b: Some("adj1"), min_b: "-2147483647", max_b: "2147483647", pos_x: "x1", pos_y: "y1" },
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj4"), min_a: "-2147483647", max_a: "2147483647", ref_b: Some("adj3"), min_b: "-2147483647", max_b: "2147483647", pos_x: "x2", pos_y: "y2" },
        ],
        "borderCallout2" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj2"), min_a: "-2147483647", max_a: "2147483647", ref_b: Some("adj1"), min_b: "-2147483647", max_b: "2147483647", pos_x: "x1", pos_y: "y1" },
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj4"), min_a: "-2147483647", max_a: "2147483647", ref_b: Some("adj3"), min_b: "-2147483647", max_b: "2147483647", pos_x: "x2", pos_y: "y2" },
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj6"), min_a: "-2147483647", max_a: "2147483647", ref_b: Some("adj5"), min_b: "-2147483647", max_b: "2147483647", pos_x: "x3", pos_y: "y3" },
        ],
        "borderCallout3" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj2"), min_a: "-2147483647", max_a: "2147483647", ref_b: Some("adj1"), min_b: "-2147483647", max_b: "2147483647", pos_x: "x1", pos_y: "y1" },
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj4"), min_a: "-2147483647", max_a: "2147483647", ref_b: Some("adj3"), min_b: "-2147483647", max_b: "2147483647", pos_x: "x2", pos_y: "y2" },
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj6"), min_a: "-2147483647", max_a: "2147483647", ref_b: Some("adj5"), min_b: "-2147483647", max_b: "2147483647", pos_x: "x3", pos_y: "y3" },
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj8"), min_a: "-2147483647", max_a: "2147483647", ref_b: Some("adj7"), min_b: "-2147483647", max_b: "2147483647", pos_x: "x4", pos_y: "y4" },
        ],
        "bracePair" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj"), min_b: "0", max_b: "25000", pos_x: "l", pos_y: "x1" },
        ],
        "bracketPair" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj"), min_b: "0", max_b: "50000", pos_x: "l", pos_y: "x1" },
        ],
        "callout1" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj2"), min_a: "-2147483647", max_a: "2147483647", ref_b: Some("adj1"), min_b: "-2147483647", max_b: "2147483647", pos_x: "x1", pos_y: "y1" },
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj4"), min_a: "-2147483647", max_a: "2147483647", ref_b: Some("adj3"), min_b: "-2147483647", max_b: "2147483647", pos_x: "x2", pos_y: "y2" },
        ],
        "callout2" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj2"), min_a: "-2147483647", max_a: "2147483647", ref_b: Some("adj1"), min_b: "-2147483647", max_b: "2147483647", pos_x: "x1", pos_y: "y1" },
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj4"), min_a: "-2147483647", max_a: "2147483647", ref_b: Some("adj3"), min_b: "-2147483647", max_b: "2147483647", pos_x: "x2", pos_y: "y2" },
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj6"), min_a: "-2147483647", max_a: "2147483647", ref_b: Some("adj5"), min_b: "-2147483647", max_b: "2147483647", pos_x: "x3", pos_y: "y3" },
        ],
        "callout3" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj2"), min_a: "-2147483647", max_a: "2147483647", ref_b: Some("adj1"), min_b: "-2147483647", max_b: "2147483647", pos_x: "x1", pos_y: "y1" },
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj4"), min_a: "-2147483647", max_a: "2147483647", ref_b: Some("adj3"), min_b: "-2147483647", max_b: "2147483647", pos_x: "x2", pos_y: "y2" },
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj6"), min_a: "-2147483647", max_a: "2147483647", ref_b: Some("adj5"), min_b: "-2147483647", max_b: "2147483647", pos_x: "x3", pos_y: "y3" },
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj8"), min_a: "-2147483647", max_a: "2147483647", ref_b: Some("adj7"), min_b: "-2147483647", max_b: "2147483647", pos_x: "x4", pos_y: "y4" },
        ],
        "can" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj"), min_b: "0", max_b: "maxAdj", pos_x: "hc", pos_y: "y2" },
        ],
        "chevron" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj"), min_a: "0", max_a: "maxAdj", ref_b: None, min_b: "0", max_b: "0", pos_x: "x2", pos_y: "t" },
        ],
        "chord" => &[
            HandleDef { kind: HandleKind::Polar, ref_a: Some("adj1"), min_a: "0", max_a: "21599999", ref_b: None, min_b: "0", max_b: "0", pos_x: "x1", pos_y: "y1" },
            HandleDef { kind: HandleKind::Polar, ref_a: Some("adj2"), min_a: "0", max_a: "21599999", ref_b: None, min_b: "0", max_b: "0", pos_x: "x2", pos_y: "y2" },
        ],
        "circularArrow" => &[
            HandleDef { kind: HandleKind::Polar, ref_a: Some("adj2"), min_a: "0", max_a: "maxAng", ref_b: None, min_b: "0", max_b: "0", pos_x: "xA", pos_y: "yA" },
            HandleDef { kind: HandleKind::Polar, ref_a: Some("adj4"), min_a: "0", max_a: "21599999", ref_b: None, min_b: "0", max_b: "0", pos_x: "xE", pos_y: "yE" },
            HandleDef { kind: HandleKind::Polar, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj1"), min_b: "0", max_b: "maxAdj1", pos_x: "xF", pos_y: "yF" },
            HandleDef { kind: HandleKind::Polar, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj5"), min_b: "0", max_b: "25000", pos_x: "xB", pos_y: "yB" },
        ],
        "cloudCallout" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj1"), min_a: "-2147483647", max_a: "2147483647", ref_b: Some("adj2"), min_b: "-2147483647", max_b: "2147483647", pos_x: "xPos", pos_y: "yPos" },
        ],
        "corner" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj1"), min_b: "0", max_b: "maxAdj1", pos_x: "l", pos_y: "y1" },
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj2"), min_a: "0", max_a: "maxAdj2", ref_b: None, min_b: "0", max_b: "0", pos_x: "x1", pos_y: "t" },
        ],
        "cube" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj"), min_b: "0", max_b: "100000", pos_x: "l", pos_y: "y1" },
        ],
        "curvedConnector3" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj1"), min_a: "-2147483647", max_a: "2147483647", ref_b: None, min_b: "0", max_b: "0", pos_x: "x2", pos_y: "vc" },
        ],
        "curvedConnector4" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj1"), min_a: "-2147483647", max_a: "2147483647", ref_b: None, min_b: "0", max_b: "0", pos_x: "x2", pos_y: "y1" },
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj2"), min_b: "-2147483647", max_b: "2147483647", pos_x: "x3", pos_y: "y4" },
        ],
        "curvedConnector5" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj1"), min_a: "-2147483647", max_a: "2147483647", ref_b: None, min_b: "0", max_b: "0", pos_x: "x3", pos_y: "y1" },
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj2"), min_b: "-2147483647", max_b: "2147483647", pos_x: "x1", pos_y: "y4" },
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj3"), min_a: "-2147483647", max_a: "2147483647", ref_b: None, min_b: "0", max_b: "0", pos_x: "x6", pos_y: "y5" },
        ],
        "curvedDownArrow" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj1"), min_a: "0", max_a: "adj2", ref_b: None, min_b: "0", max_b: "0", pos_x: "x7", pos_y: "y1" },
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj2"), min_a: "0", max_a: "maxAdj2", ref_b: None, min_b: "0", max_b: "0", pos_x: "x4", pos_y: "b" },
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj3"), min_b: "0", max_b: "maxAdj3", pos_x: "r", pos_y: "y1" },
        ],
        "curvedLeftArrow" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj1"), min_b: "0", max_b: "a2", pos_x: "x1", pos_y: "y5" },
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj2"), min_b: "0", max_b: "maxAdj2", pos_x: "r", pos_y: "y4" },
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj3"), min_a: "0", max_a: "maxAdj3", ref_b: None, min_b: "0", max_b: "0", pos_x: "x1", pos_y: "b" },
        ],
        "curvedRightArrow" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj1"), min_b: "0", max_b: "a2", pos_x: "x1", pos_y: "y5" },
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj2"), min_b: "0", max_b: "maxAdj2", pos_x: "r", pos_y: "y4" },
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj3"), min_a: "0", max_a: "maxAdj3", ref_b: None, min_b: "0", max_b: "0", pos_x: "x1", pos_y: "b" },
        ],
        "curvedUpArrow" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj1"), min_a: "0", max_a: "a2", ref_b: None, min_b: "0", max_b: "0", pos_x: "x7", pos_y: "y1" },
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj2"), min_a: "0", max_a: "maxAdj2", ref_b: None, min_b: "0", max_b: "0", pos_x: "x4", pos_y: "t" },
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj3"), min_b: "0", max_b: "maxAdj3", pos_x: "r", pos_y: "y1" },
        ],
        "diagStripe" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj"), min_b: "0", max_b: "100000", pos_x: "l", pos_y: "y2" },
        ],
        "donut" => &[
            HandleDef { kind: HandleKind::Polar, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj"), min_b: "0", max_b: "50000", pos_x: "dr", pos_y: "vc" },
        ],
        "doubleWave" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj1"), min_b: "0", max_b: "12500", pos_x: "l", pos_y: "y1" },
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj2"), min_a: "-10000", max_a: "10000", ref_b: None, min_b: "0", max_b: "0", pos_x: "xAdj", pos_y: "b" },
        ],
        "downArrow" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj1"), min_a: "0", max_a: "100000", ref_b: None, min_b: "0", max_b: "0", pos_x: "x1", pos_y: "t" },
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj2"), min_b: "0", max_b: "maxAdj2", pos_x: "l", pos_y: "y1" },
        ],
        "downArrowCallout" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj1"), min_a: "0", max_a: "maxAdj1", ref_b: None, min_b: "0", max_b: "0", pos_x: "x2", pos_y: "y3" },
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj2"), min_a: "0", max_a: "maxAdj2", ref_b: None, min_b: "0", max_b: "0", pos_x: "x1", pos_y: "b" },
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj3"), min_b: "0", max_b: "maxAdj3", pos_x: "r", pos_y: "y3" },
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj4"), min_b: "0", max_b: "maxAdj4", pos_x: "l", pos_y: "y2" },
        ],
        "ellipseRibbon" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj1"), min_b: "0", max_b: "100000", pos_x: "hc", pos_y: "q1" },
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj2"), min_a: "25000", max_a: "75000", ref_b: None, min_b: "0", max_b: "0", pos_x: "x2", pos_y: "b" },
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj3"), min_b: "minAdj3", max_b: "a1", pos_x: "l", pos_y: "y8" },
        ],
        "ellipseRibbon2" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj1"), min_b: "0", max_b: "100000", pos_x: "hc", pos_y: "rh" },
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj2"), min_a: "25000", max_a: "100000", ref_b: None, min_b: "0", max_b: "0", pos_x: "x2", pos_y: "t" },
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj3"), min_b: "minAdj3", max_b: "a1", pos_x: "l", pos_y: "dy1" },
        ],
        "foldedCorner" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj"), min_a: "0", max_a: "50000", ref_b: None, min_b: "0", max_b: "0", pos_x: "x1", pos_y: "b" },
        ],
        "frame" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj1"), min_a: "0", max_a: "50000", ref_b: None, min_b: "0", max_b: "0", pos_x: "x1", pos_y: "t" },
        ],
        "gear6" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj1"), min_b: "0", max_b: "20000", pos_x: "xD6", pos_y: "yD6" },
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj2"), min_a: "0", max_a: "5358", ref_b: None, min_b: "0", max_b: "0", pos_x: "xA6", pos_y: "yD6" },
        ],
        "gear9" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj1"), min_b: "0", max_b: "20000", pos_x: "xD9", pos_y: "yD9" },
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj2"), min_a: "0", max_a: "2679", ref_b: None, min_b: "0", max_b: "0", pos_x: "xA9", pos_y: "yD9" },
        ],
        "halfFrame" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj1"), min_b: "0", max_b: "maxAdj1", pos_x: "l", pos_y: "y1" },
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj2"), min_a: "0", max_a: "maxAdj2", ref_b: None, min_b: "0", max_b: "0", pos_x: "x1", pos_y: "t" },
        ],
        "hexagon" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj"), min_a: "0", max_a: "maxAdj", ref_b: None, min_b: "0", max_b: "0", pos_x: "x1", pos_y: "t" },
        ],
        "homePlate" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj"), min_a: "0", max_a: "maxAdj", ref_b: None, min_b: "0", max_b: "0", pos_x: "x1", pos_y: "t" },
        ],
        "horizontalScroll" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj"), min_a: "0", max_a: "25000", ref_b: None, min_b: "0", max_b: "0", pos_x: "ch", pos_y: "t" },
        ],
        "leftArrow" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj1"), min_b: "0", max_b: "100000", pos_x: "r", pos_y: "y1" },
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj2"), min_a: "0", max_a: "maxAdj2", ref_b: None, min_b: "0", max_b: "0", pos_x: "x2", pos_y: "t" },
        ],
        "upArrow" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj1"), min_a: "0", max_a: "100000", ref_b: None, min_b: "0", max_b: "0", pos_x: "x1", pos_y: "b" },
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj2"), min_b: "0", max_b: "maxAdj2", pos_x: "l", pos_y: "y2" },
        ],
        "leftArrowCallout" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj1"), min_b: "0", max_b: "maxAdj1", pos_x: "x1", pos_y: "y2" },
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj2"), min_b: "0", max_b: "maxAdj2", pos_x: "l", pos_y: "y1" },
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj3"), min_a: "0", max_a: "maxAdj3", ref_b: None, min_b: "0", max_b: "0", pos_x: "x1", pos_y: "t" },
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj4"), min_a: "0", max_a: "maxAdj4", ref_b: None, min_b: "0", max_b: "0", pos_x: "x2", pos_y: "b" },
        ],
        "leftBrace" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj1"), min_b: "0", max_b: "maxAdj1", pos_x: "hc", pos_y: "y1" },
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj2"), min_b: "0", max_b: "100000", pos_x: "l", pos_y: "y3" },
        ],
        "leftBracket" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj"), min_b: "0", max_b: "maxAdj", pos_x: "l", pos_y: "y1" },
        ],
        "leftCircularArrow" => &[
            HandleDef { kind: HandleKind::Polar, ref_a: Some("adj2"), min_a: "minAng", max_a: "0", ref_b: None, min_b: "0", max_b: "0", pos_x: "xA", pos_y: "yA" },
            HandleDef { kind: HandleKind::Polar, ref_a: Some("adj4"), min_a: "0", max_a: "21599999", ref_b: None, min_b: "0", max_b: "0", pos_x: "xE", pos_y: "yE" },
            HandleDef { kind: HandleKind::Polar, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj1"), min_b: "0", max_b: "maxAdj1", pos_x: "xF", pos_y: "yF" },
            HandleDef { kind: HandleKind::Polar, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj5"), min_b: "0", max_b: "25000", pos_x: "xB", pos_y: "yB" },
        ],
        "leftRightArrow" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj1"), min_b: "0", max_b: "100000", pos_x: "x3", pos_y: "y1" },
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj2"), min_a: "0", max_a: "maxAdj2", ref_b: None, min_b: "0", max_b: "0", pos_x: "x2", pos_y: "t" },
        ],
        "leftRightArrowCallout" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj1"), min_b: "0", max_b: "maxAdj1", pos_x: "x1", pos_y: "y2" },
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj2"), min_b: "0", max_b: "maxAdj2", pos_x: "l", pos_y: "y1" },
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj3"), min_a: "0", max_a: "maxAdj3", ref_b: None, min_b: "0", max_b: "0", pos_x: "x1", pos_y: "t" },
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj4"), min_a: "0", max_a: "maxAdj4", ref_b: None, min_b: "0", max_b: "0", pos_x: "x2", pos_y: "b" },
        ],
        "leftRightCircularArrow" => &[
            HandleDef { kind: HandleKind::Polar, ref_a: Some("adj2"), min_a: "0", max_a: "maxAng", ref_b: None, min_b: "0", max_b: "0", pos_x: "xA", pos_y: "yA" },
            HandleDef { kind: HandleKind::Polar, ref_a: Some("adj4"), min_a: "0", max_a: "21599999", ref_b: None, min_b: "0", max_b: "0", pos_x: "xE", pos_y: "yE" },
            HandleDef { kind: HandleKind::Polar, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj1"), min_b: "0", max_b: "maxAdj1", pos_x: "xF", pos_y: "yF" },
            HandleDef { kind: HandleKind::Polar, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj5"), min_b: "0", max_b: "25000", pos_x: "xB", pos_y: "yB" },
        ],
        "leftRightRibbon" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj1"), min_b: "0", max_b: "maxAdj1", pos_x: "x4", pos_y: "ry2" },
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj2"), min_a: "0", max_a: "maxAdj2", ref_b: None, min_b: "0", max_b: "0", pos_x: "x1", pos_y: "t" },
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj3"), min_b: "0", max_b: "33333", pos_x: "x3", pos_y: "ry2" },
        ],
        "leftRightUpArrow" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj1"), min_a: "0", max_a: "maxAdj1", ref_b: None, min_b: "0", max_b: "0", pos_x: "x3", pos_y: "x1" },
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj2"), min_a: "0", max_a: "50000", ref_b: None, min_b: "0", max_b: "0", pos_x: "x2", pos_y: "t" },
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj3"), min_b: "0", max_b: "maxAdj3", pos_x: "r", pos_y: "x1" },
        ],
        "leftUpArrow" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj1"), min_b: "0", max_b: "maxAdj1", pos_x: "x3", pos_y: "y3" },
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj2"), min_a: "0", max_a: "50000", ref_b: None, min_b: "0", max_b: "0", pos_x: "x2", pos_y: "t" },
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj3"), min_b: "0", max_b: "maxAdj3", pos_x: "x3", pos_y: "x1" },
        ],
        "mathDivide" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj1"), min_b: "1000", max_b: "36745", pos_x: "l", pos_y: "y3" },
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj2"), min_b: "0", max_b: "maxAdj2", pos_x: "r", pos_y: "y2" },
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj3"), min_a: "1000", max_a: "maxAdj3", ref_b: None, min_b: "0", max_b: "0", pos_x: "x2", pos_y: "t" },
        ],
        "mathEqual" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj1"), min_b: "0", max_b: "36745", pos_x: "l", pos_y: "y1" },
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj2"), min_b: "0", max_b: "mAdj2", pos_x: "r", pos_y: "y2" },
        ],
        "mathMinus" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj1"), min_b: "0", max_b: "100000", pos_x: "l", pos_y: "y1" },
        ],
        "mathMultiply" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj1"), min_b: "0", max_b: "51965", pos_x: "l", pos_y: "th" },
        ],
        "mathNotEqual" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj1"), min_b: "0", max_b: "50000", pos_x: "l", pos_y: "y1" },
            HandleDef { kind: HandleKind::Polar, ref_a: Some("adj2"), min_a: "4200000", max_a: "6600000", ref_b: None, min_b: "0", max_b: "0", pos_x: "lx", pos_y: "t" },
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj3"), min_b: "0", max_b: "maxAdj3", pos_x: "r", pos_y: "y2" },
        ],
        "mathPlus" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj1"), min_b: "0", max_b: "73490", pos_x: "l", pos_y: "y2" },
        ],
        "moon" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj"), min_a: "0", max_a: "87500", ref_b: None, min_b: "0", max_b: "0", pos_x: "g0w", pos_y: "vc" },
        ],
        "nonIsoscelesTrapezoid" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj1"), min_a: "0", max_a: "maxAdj", ref_b: None, min_b: "0", max_b: "0", pos_x: "x2", pos_y: "t" },
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj2"), min_a: "0", max_a: "maxAdj", ref_b: None, min_b: "0", max_b: "0", pos_x: "x3", pos_y: "t" },
        ],
        "noSmoking" => &[
            HandleDef { kind: HandleKind::Polar, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj"), min_b: "0", max_b: "50000", pos_x: "dr", pos_y: "vc" },
        ],
        "notchedRightArrow" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj1"), min_b: "0", max_b: "100000", pos_x: "r", pos_y: "y1" },
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj2"), min_a: "0", max_a: "maxAdj2", ref_b: None, min_b: "0", max_b: "0", pos_x: "x2", pos_y: "t" },
        ],
        "octagon" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj"), min_a: "0", max_a: "50000", ref_b: None, min_b: "0", max_b: "0", pos_x: "x1", pos_y: "t" },
        ],
        "parallelogram" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj"), min_a: "0", max_a: "maxAdj", ref_b: None, min_b: "0", max_b: "0", pos_x: "x2", pos_y: "t" },
        ],
        "pie" => &[
            HandleDef { kind: HandleKind::Polar, ref_a: Some("adj1"), min_a: "0", max_a: "21599999", ref_b: None, min_b: "0", max_b: "0", pos_x: "x1", pos_y: "y1" },
            HandleDef { kind: HandleKind::Polar, ref_a: Some("adj2"), min_a: "0", max_a: "21599999", ref_b: None, min_b: "0", max_b: "0", pos_x: "x2", pos_y: "y2" },
        ],
        "plaque" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj"), min_a: "0", max_a: "50000", ref_b: None, min_b: "0", max_b: "0", pos_x: "x1", pos_y: "t" },
        ],
        "plus" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj"), min_a: "0", max_a: "50000", ref_b: None, min_b: "0", max_b: "0", pos_x: "x1", pos_y: "t" },
        ],
        "quadArrow" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj1"), min_a: "0", max_a: "maxAdj1", ref_b: None, min_b: "0", max_b: "0", pos_x: "x3", pos_y: "x1" },
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj2"), min_a: "0", max_a: "50000", ref_b: None, min_b: "0", max_b: "0", pos_x: "x2", pos_y: "t" },
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj3"), min_b: "0", max_b: "maxAdj3", pos_x: "r", pos_y: "x1" },
        ],
        "quadArrowCallout" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj1"), min_a: "0", max_a: "maxAdj1", ref_b: None, min_b: "0", max_b: "0", pos_x: "x4", pos_y: "ah" },
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj2"), min_a: "0", max_a: "50000", ref_b: None, min_b: "0", max_b: "0", pos_x: "x3", pos_y: "t" },
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj3"), min_b: "0", max_b: "maxAdj3", pos_x: "r", pos_y: "ah" },
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj4"), min_b: "a1", max_b: "maxAdj4", pos_x: "l", pos_y: "y2" },
        ],
        "ribbon" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj1"), min_b: "0", max_b: "33333", pos_x: "hc", pos_y: "y2" },
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj2"), min_a: "25000", max_a: "75000", ref_b: None, min_b: "0", max_b: "0", pos_x: "x2", pos_y: "t" },
        ],
        "ribbon2" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj1"), min_b: "0", max_b: "33333", pos_x: "hc", pos_y: "y2" },
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj2"), min_a: "25000", max_a: "75000", ref_b: None, min_b: "0", max_b: "0", pos_x: "x2", pos_y: "b" },
        ],
        "rightArrow" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj1"), min_b: "0", max_b: "100000", pos_x: "l", pos_y: "y1" },
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj2"), min_a: "0", max_a: "maxAdj2", ref_b: None, min_b: "0", max_b: "0", pos_x: "x1", pos_y: "t" },
        ],
        "rightArrowCallout" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj1"), min_b: "0", max_b: "maxAdj1", pos_x: "x3", pos_y: "y2" },
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj2"), min_b: "0", max_b: "maxAdj2", pos_x: "r", pos_y: "y1" },
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj3"), min_a: "0", max_a: "maxAdj3", ref_b: None, min_b: "0", max_b: "0", pos_x: "x3", pos_y: "t" },
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj4"), min_a: "0", max_a: "maxAdj4", ref_b: None, min_b: "0", max_b: "0", pos_x: "x2", pos_y: "b" },
        ],
        "rightBrace" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj1"), min_b: "0", max_b: "maxAdj1", pos_x: "hc", pos_y: "y1" },
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj2"), min_b: "0", max_b: "100000", pos_x: "r", pos_y: "y3" },
        ],
        "rightBracket" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj"), min_b: "0", max_b: "maxAdj", pos_x: "r", pos_y: "y1" },
        ],
        "round1Rect" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj"), min_a: "0", max_a: "50000", ref_b: None, min_b: "0", max_b: "0", pos_x: "x1", pos_y: "t" },
        ],
        "round2DiagRect" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj1"), min_a: "0", max_a: "50000", ref_b: None, min_b: "0", max_b: "0", pos_x: "x1", pos_y: "t" },
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj2"), min_a: "0", max_a: "50000", ref_b: None, min_b: "0", max_b: "0", pos_x: "x2", pos_y: "t" },
        ],
        "round2SameRect" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj1"), min_a: "0", max_a: "50000", ref_b: None, min_b: "0", max_b: "0", pos_x: "tx2", pos_y: "t" },
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj2"), min_a: "0", max_a: "50000", ref_b: None, min_b: "0", max_b: "0", pos_x: "bx1", pos_y: "b" },
        ],
        "roundRect" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj"), min_a: "0", max_a: "50000", ref_b: None, min_b: "0", max_b: "0", pos_x: "x1", pos_y: "t" },
        ],
        "smileyFace" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj"), min_b: "-4653", max_b: "4653", pos_x: "hc", pos_y: "y4" },
        ],
        "snip1Rect" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj"), min_a: "0", max_a: "50000", ref_b: None, min_b: "0", max_b: "0", pos_x: "x1", pos_y: "t" },
        ],
        "snip2DiagRect" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj1"), min_a: "0", max_a: "50000", ref_b: None, min_b: "0", max_b: "0", pos_x: "lx1", pos_y: "t" },
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj2"), min_a: "0", max_a: "50000", ref_b: None, min_b: "0", max_b: "0", pos_x: "rx2", pos_y: "t" },
        ],
        "snip2SameRect" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj1"), min_a: "0", max_a: "50000", ref_b: None, min_b: "0", max_b: "0", pos_x: "tx2", pos_y: "t" },
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj2"), min_a: "0", max_a: "50000", ref_b: None, min_b: "0", max_b: "0", pos_x: "bx1", pos_y: "b" },
        ],
        "snipRoundRect" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj1"), min_a: "0", max_a: "50000", ref_b: None, min_b: "0", max_b: "0", pos_x: "x1", pos_y: "t" },
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj2"), min_a: "0", max_a: "50000", ref_b: None, min_b: "0", max_b: "0", pos_x: "x2", pos_y: "t" },
        ],
        "star10" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj"), min_b: "0", max_b: "50000", pos_x: "hc", pos_y: "yAdj" },
        ],
        "star12" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj"), min_b: "0", max_b: "50000", pos_x: "hc", pos_y: "yAdj" },
        ],
        "star16" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj"), min_b: "0", max_b: "50000", pos_x: "hc", pos_y: "yAdj" },
        ],
        "star24" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj"), min_b: "0", max_b: "50000", pos_x: "hc", pos_y: "yAdj" },
        ],
        "star32" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj"), min_b: "0", max_b: "50000", pos_x: "hc", pos_y: "yAdj" },
        ],
        "star4" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj"), min_b: "0", max_b: "50000", pos_x: "hc", pos_y: "yAdj" },
        ],
        "star5" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj"), min_b: "0", max_b: "50000", pos_x: "hc", pos_y: "yAdj" },
        ],
        "star6" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj"), min_b: "0", max_b: "50000", pos_x: "hc", pos_y: "yAdj" },
        ],
        "star7" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj"), min_b: "0", max_b: "50000", pos_x: "hc", pos_y: "yAdj" },
        ],
        "star8" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj"), min_b: "0", max_b: "50000", pos_x: "hc", pos_y: "yAdj" },
        ],
        "stripedRightArrow" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj1"), min_b: "0", max_b: "100000", pos_x: "l", pos_y: "y1" },
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj2"), min_a: "0", max_a: "maxAdj2", ref_b: None, min_b: "0", max_b: "0", pos_x: "x5", pos_y: "t" },
        ],
        "sun" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj"), min_a: "12500", max_a: "46875", ref_b: None, min_b: "0", max_b: "0", pos_x: "x19", pos_y: "vc" },
        ],
        "swooshArrow" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj1"), min_b: "1", max_b: "75000", pos_x: "xF", pos_y: "yF" },
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj2"), min_a: "0", max_a: "maxAdj2", ref_b: None, min_b: "0", max_b: "0", pos_x: "xB", pos_y: "yB" },
        ],
        "teardrop" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj"), min_a: "0", max_a: "200000", ref_b: None, min_b: "0", max_b: "0", pos_x: "x1", pos_y: "t" },
        ],
        "trapezoid" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj"), min_a: "0", max_a: "maxAdj", ref_b: None, min_b: "0", max_b: "0", pos_x: "x2", pos_y: "t" },
        ],
        "triangle" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj"), min_a: "0", max_a: "100000", ref_b: None, min_b: "0", max_b: "0", pos_x: "x2", pos_y: "t" },
        ],
        "upArrowCallout" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj1"), min_a: "0", max_a: "maxAdj1", ref_b: None, min_b: "0", max_b: "0", pos_x: "x2", pos_y: "y1" },
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj2"), min_a: "0", max_a: "maxAdj2", ref_b: None, min_b: "0", max_b: "0", pos_x: "x1", pos_y: "t" },
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj3"), min_b: "0", max_b: "maxAdj3", pos_x: "r", pos_y: "y1" },
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj4"), min_b: "0", max_b: "maxAdj4", pos_x: "l", pos_y: "y2" },
        ],
        "upDownArrow" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj1"), min_a: "0", max_a: "100000", ref_b: None, min_b: "0", max_b: "0", pos_x: "x1", pos_y: "y3" },
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj2"), min_b: "0", max_b: "maxAdj2", pos_x: "l", pos_y: "y2" },
        ],
        "upDownArrowCallout" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj1"), min_a: "0", max_a: "maxAdj1", ref_b: None, min_b: "0", max_b: "0", pos_x: "x2", pos_y: "y1" },
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj2"), min_a: "0", max_a: "maxAdj2", ref_b: None, min_b: "0", max_b: "0", pos_x: "x1", pos_y: "t" },
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj3"), min_b: "0", max_b: "maxAdj3", pos_x: "r", pos_y: "y1" },
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj4"), min_b: "0", max_b: "maxAdj4", pos_x: "l", pos_y: "y2" },
        ],
        "uturnArrow" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj1"), min_a: "0", max_a: "maxAdj1", ref_b: None, min_b: "0", max_b: "0", pos_x: "th", pos_y: "b" },
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj2"), min_a: "0", max_a: "25000", ref_b: None, min_b: "0", max_b: "0", pos_x: "x6", pos_y: "b" },
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj3"), min_b: "0", max_b: "maxAdj3", pos_x: "x6", pos_y: "y4" },
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj4"), min_a: "0", max_a: "maxAdj4", ref_b: None, min_b: "0", max_b: "0", pos_x: "bd", pos_y: "t" },
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj5"), min_b: "minAdj5", max_b: "100000", pos_x: "r", pos_y: "y5" },
        ],
        "verticalScroll" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj"), min_b: "0", max_b: "25000", pos_x: "l", pos_y: "ch" },
        ],
        "wave" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: None, min_a: "0", max_a: "0", ref_b: Some("adj1"), min_b: "0", max_b: "20000", pos_x: "l", pos_y: "y1" },
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj2"), min_a: "-10000", max_a: "10000", ref_b: None, min_b: "0", max_b: "0", pos_x: "xAdj", pos_y: "b" },
        ],
        "wedgeEllipseCallout" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj1"), min_a: "-2147483647", max_a: "2147483647", ref_b: Some("adj2"), min_b: "-2147483647", max_b: "2147483647", pos_x: "xPos", pos_y: "yPos" },
        ],
        "wedgeRectCallout" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj1"), min_a: "-2147483647", max_a: "2147483647", ref_b: Some("adj2"), min_b: "-2147483647", max_b: "2147483647", pos_x: "xPos", pos_y: "yPos" },
        ],
        "wedgeRoundRectCallout" => &[
            HandleDef { kind: HandleKind::Xy, ref_a: Some("adj1"), min_a: "-2147483647", max_a: "2147483647", ref_b: Some("adj2"), min_b: "-2147483647", max_b: "2147483647", pos_x: "xPos", pos_y: "yPos" },
        ],
        _ => &[],
    }
}
