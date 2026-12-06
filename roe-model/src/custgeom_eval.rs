//! ROE-MOD(v374): RPPT-011 custGeom 的 gdLst 运行时求值(guide 名是 XML 里读出的字符串,
//! 不能复用以 &'static str 为键的 preset_geometry::eval_guide,故独立实现,语义逐条对齐它)。
use std::collections::HashMap;
use crate::preset_geometry::builtin_constants;

const C_TO_RAD: f64 = std::f64::consts::PI / (60_000.0 * 180.0);
const C_TO_DEG: f64 = 1.0 / C_TO_RAD;

fn cos_(a: f64) -> f64 { (a * C_TO_RAD).cos() }
fn sin_(a: f64) -> f64 { (a * C_TO_RAD).sin() }
fn tan_(a: f64) -> f64 { (a * C_TO_RAD).tan() }
fn atan2_(y: f64, x: f64) -> f64 { y.atan2(x) * C_TO_DEG }

/// 数字字面量或 guide 名 -> 数值。只有首字符是数字/符号/小数点才按数字解析,
/// 避免 "inf"/"nan" 之类的名字被误判。找不到按 0。
fn tok(ctx: &HashMap<String, f64>, t: &str) -> f64 {
    let c = t.chars().next().unwrap_or(' ');
    if c.is_ascii_digit() || c == '-' || c == '+' || c == '.' {
        if let Ok(v) = t.parse::<f64>() { return v; }
    }
    *ctx.get(t).unwrap_or(&0.0)
}

pub fn token_f32(ctx: &HashMap<String, f64>, t: &str) -> f32 {
    tok(ctx, t) as f32
}

/// 按顺序求值 (name, fmla) 列表。w/h 为形状宽高(EMU)。同名后者覆盖前者。
pub fn eval_guides_dyn(gds: &[(String, String)], w: f64, h: f64) -> HashMap<String, f64> {
    let mut ctx: HashMap<String, f64> = builtin_constants(w, h)
        .into_iter().map(|(k, v)| (k.to_string(), v)).collect();
    // OOXML 里这几个常量名是数字开头,builtin_constants 里带下划线
    for (a, b) in [("3cd4", "_3cd4"), ("3cd8", "_3cd8"), ("5cd8", "_5cd8"), ("7cd8", "_7cd8")] {
        if let Some(v) = ctx.get(b).copied() { ctx.insert(a.to_string(), v); }
    }
    for (name, fmla) in gds {
        let parts: Vec<&str> = fmla.split_whitespace().collect();
        if parts.is_empty() { continue; }
        let x = parts.get(1).map(|t| tok(&ctx, t)).unwrap_or(0.0);
        let y = parts.get(2).map(|t| tok(&ctx, t)).unwrap_or(0.0);
        let z = parts.get(3).map(|t| tok(&ctx, t)).unwrap_or(0.0);
        let r = match parts[0] {
            "*/" => if z != 0.0 { x * y / z } else { 0.0 },
            "+-" => x + y - z,
            "+/" => if z != 0.0 { (x + y) / z } else { 0.0 },
            "?:" => if x > 0.0 { y } else { z },
            "abs" => x.abs(),
            "at2" => atan2_(y, x),
            "cat2" => x * cos_(atan2_(z, y)),
            "cos" => x * cos_(y),
            "max" => x.max(y),
            "min" => x.min(y),
            "mod" => (x * x + y * y + z * z).sqrt(),
            "pin" => if y < x { x } else if y > z { z } else { y },
            "sat2" => x * sin_(atan2_(z, y)),
            "sin" => x * sin_(y),
            "sqrt" => x.sqrt(),
            "tan" => x * tan_(y),
            "val" => x,
            _ => 0.0,
        };
        let r = if r.is_nan() { 0.0 } else { r };
        ctx.insert(name.clone(), r);
    }
    ctx
}
