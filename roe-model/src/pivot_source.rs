//! v359: 透视表源数据视图。刷新路径与解析路径共用:按 source_ref 裁剪(平移到 0,0)、补日期派生列、补缓存空白行。
use crate::calc::{CellValue, PivotDerivedCol, Sheet, SparseGrid};

fn parse_a1(s: &str) -> Option<(u32, u32)> {
    let s = s.trim().replace('$', "");
    let (mut col, mut row) = (0u32, 0u32);
    let (mut hc, mut hr) = (false, false);
    for ch in s.chars() {
        if ch.is_ascii_alphabetic() && !hr {
            col = col * 26 + (ch.to_ascii_uppercase() as u32 - 'A' as u32 + 1);
            hc = true;
        } else if ch.is_ascii_digit() {
            row = row * 10 + ch.to_digit(10)?;
            hr = true;
        } else {
            return None;
        }
    }
    if !hc || !hr || row == 0 { return None; }
    Some((row - 1, col - 1))
}

/// "A1:D2304" / "'表'!A1:D5" -> (r1, c1, r2, c2),0 起
pub fn parse_range(r: &str) -> Option<(u32, u32, u32, u32)> {
    let r = r.rsplit('!').next()?;
    let mut it = r.split(':');
    let a = parse_a1(it.next()?)?;
    let b = match it.next() { Some(x) => parse_a1(x)?, None => a };
    Some((a.0, a.1, b.0, b.1))
}

/// Excel 序列号(1900 系统) -> (年, 月, 日);小于 61 返回 None
pub fn serial_to_ymd(serial: f64) -> Option<(i32, u32, u32)> {
    if !serial.is_finite() || serial < 61.0 { return None; }
    let days = serial.floor() as i64 - 25569;
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let year = if m <= 2 { y + 1 } else { y } as i32;
    Some((year, m, d))
}

/// 返回裁剪并补好派生列的源表视图;source_ref 解析失败返回 None(调用方按原表处理)。
pub fn build_source_view(
    cells: &SparseGrid,
    source_ref: &str,
    derived: &[PivotDerivedCol],
    cache_record_count: Option<u32>,
) -> Option<SparseGrid> {
    let (sr1, sc1, sr2, sc2) = parse_range(source_ref)?;
    if sr2 < sr1 || sc2 < sc1 { return None; }
    let mut trimmed = Sheet::default().cells;
    for r in sr1..=sr2 {
        for c in sc1..=sc2 {
            let v = cells.get(r, c);
            if !matches!(v, CellValue::Empty) {
                trimmed.set(r - sr1, c - sc1, v);
            }
        }
    }
    let mut extra_k: u32 = 0;
    for d in derived {
        let bc = sc1 + d.base_index as u32;
        let in_place = matches!(cells.get(sr1, bc), CellValue::Text(ref t) if *t == d.name);
        let dc = if in_place { bc } else { let x = (sc2 + 1) + extra_k; extra_k += 1; x };
        if !in_place {
            trimmed.set(0, dc - sc1, CellValue::Text(d.name.clone()));
        }
        for r in (sr1 + 1)..=sr2 {
            if let CellValue::Number(n) = cells.get(r, bc) {
                if let Some((y, mo, _)) = serial_to_ymd(n) {
                    let v = match d.group_by.as_str() {
                        "quarters" => ((mo - 1) / 3 + 1) as f64,
                        "months" => mo as f64,
                        _ => y as f64,
                    };
                    trimmed.set(r - sr1, dc - sc1, CellValue::Number(v));
                }
            }
        }
    }
    if let Some(rc) = cache_record_count {
        let mut have_rows: u32 = 0;
        for (_, col) in trimmed.cols.iter() {
            for b in col.blocks.iter() {
                have_rows = have_rows.max(b.start_row + b.values.len() as u32);
            }
        }
        if rc + 1 > have_rows {
            trimmed.set(rc, 0, CellValue::Empty);
        }
    }
    Some(trimmed)
}
