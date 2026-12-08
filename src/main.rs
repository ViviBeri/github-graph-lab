use std::{
    env,
    fs::{self, OpenOptions},
    io::Write,
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};
const START: i64 = 1765065600; // 2025-12-07T00:00:00Z
fn date_from_days(days: i64) -> (i64, i64, i64) {
    let z = days + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let mut y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = mp + if mp < 10 { 3 } else { -9 };
    y += i64::from(m <= 2);
    (y, m, d)
}
fn date_text(days: i64) -> String {
    let (y, m, d) = date_from_days(days);
    format!("{y:04}-{m:02}-{d:02}")
}
fn date_for(x: usize, y: usize) -> Result<String, String> {
    if x > 52 {
        return Err("x must be an integer from 0 to 52.".into());
    }
    if y > 6 {
        return Err("y must be an integer from 0 to 6.".into());
    }
    let n = (x * 7 + y) as i64;
    if n > 370 {
        return Err("Square is outside the configured date range.".into());
    }
    Ok(date_text(START / 86400 + n))
}
fn summary(s: &str) -> Result<String, String> {
    let s = s.trim();
    let n = s.chars().count();
    if !(20..=500).contains(&n) {
        return Err("Activity summary must contain 20–500 characters.".into());
    }
    if s.chars()
        .any(|c| c.is_control() && c != '\n' && c != '\r' && c != '\t')
    {
        return Err("Activity summary contains invalid control characters.".into());
    }
    Ok(s.into())
}
fn esc(s: &str) -> String {
    let mut o = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            '\t' => o.push_str("\\t"),
            c if c.is_control() => o.push_str(&format!("\\u{:04x}", c as u32)),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}
fn field(line: &str, key: &str) -> Option<String> {
    let n = format!("\"{key}\":");
    let r = line.get(line.find(&n)? + n.len()..)?.trim_start();
    let mut it = r.strip_prefix('"')?.chars();
    let mut out = String::new();
    while let Some(c) = it.next() {
        match c {
            '"' => return Some(out),
            '\\' => match it.next()? {
                '"' => out.push('"'),
                '\\' => out.push('\\'),
                'n' => out.push('\n'),
                'r' => out.push('\r'),
                't' => out.push('\t'),
                _ => return None,
            },
            c if c.is_control() => return None,
            c => out.push(c),
        }
    }
    None
}
fn validate_log(s: &str) -> Result<(), String> {
    for (i, l) in s.lines().enumerate() {
        let t = field(l, "timestamp");
        let d = field(l, "date");
        let valid = l.trim().starts_with('{')
            && l.trim().ends_with('}')
            && field(l, "source").as_deref() == Some("workflow_dispatch")
            && field(l, "actor").is_some_and(|v| !v.trim().is_empty())
            && field(l, "summary").is_some_and(|v| summary(&v).is_ok())
            && t.as_ref().is_some_and(|v| {
                v.len() == 20 && v.ends_with('Z') && v.as_bytes().get(10) == Some(&b'T')
            })
            && d.as_ref()
                .zip(t.as_ref())
                .is_some_and(|(a, b)| a == &b[..10]);
        if !valid {
            return Err(format!("Invalid activity record on line {}.", i + 1));
        }
    }
    Ok(())
}
fn log_activity() -> Result<(), String> {
    let s = summary(&env::var("ACTIVITY_SUMMARY").map_err(|_| "ACTIVITY_SUMMARY is required.")?)?;
    let actor = env::var("GITHUB_ACTOR").map_err(|_| "GITHUB_ACTOR is required.")?;
    if actor.trim().is_empty() {
        return Err("A valid GitHub actor is required.".into());
    }
    let p = Path::new("activity-log.jsonl");
    let old = fs::read_to_string(p).unwrap_or_default();
    validate_log(&old)?;
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_secs() as i64;
    let day = secs.div_euclid(86400);
    let rem = secs.rem_euclid(86400);
    let date = date_text(day);
    let ts = format!(
        "{}T{:02}:{:02}:{:02}Z",
        date,
        rem / 3600,
        (rem % 3600) / 60,
        rem % 60
    );
    let line=format!("{{\"date\":{},\"timestamp\":{},\"actor\":{},\"summary\":{},\"source\":\"workflow_dispatch\"}}\n",esc(&date),esc(&ts),esc(actor.trim()),esc(&s));
    let mut f = OpenOptions::new()
        .create(true)
        .append(true)
        .open(p)
        .map_err(|e| e.to_string())?;
    f.write_all(line.as_bytes()).map_err(|e| e.to_string())?;
    println!("Recorded genuine activity for {date}.");
    Ok(())
}
fn run() -> Result<(), String> {
    let a: Vec<String> = env::args().skip(1).collect();
    if a.iter().any(|x| x == "--execute" || x == "--push") {
        return Err(
            "Synthetic graph simulations are preview-only; --execute and --push are disabled."
                .into(),
        );
    }
    if a.first().is_some_and(|x| x == "activity-log") {
        return log_activity();
    }
    println!("Contribution graph experiment\nMode: DRY RUN\nDate range: 2025-12-07 to 2026-12-12");
    if let Some(v) = a.iter().find_map(|x| x.strip_prefix("--mark=")) {
        let c: Vec<_> = v.split(',').collect();
        if c.len() != 2 {
            return Err("Use --mark=x,y.".into());
        }
        let x = c[0]
            .parse()
            .map_err(|_| "x must be an integer from 0 to 52.")?;
        let y = c[1]
            .parse()
            .map_err(|_| "y must be an integer from 0 to 6.")?;
        let d = date_for(x, y)?;
        println!("[DRY RUN] {d} — Graph experiment {d} ({x},{y})\n[DRY RUN] 1 commits planned. Nothing changed.");
        return Ok(());
    }
    if a.iter().any(|x| x == "--example-pattern") {
        println!("[DRY RUN] Example 7 x 53 pattern selected. Nothing changed.");
        return Ok(());
    }
    let n: usize = a
        .iter()
        .find_map(|x| x.strip_prefix("--count="))
        .unwrap_or("5")
        .parse()
        .map_err(|_| "n must be a positive integer.")?;
    if n == 0 {
        return Err("n must be a positive integer.".into());
    }
    println!("[DRY RUN] {n} commits planned. Nothing changed.");
    Ok(())
}
fn main() {
    if let Err(e) = run() {
        eprintln!("ERROR: {e}");
        std::process::exit(1)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn maps_grid_edges() {
        assert_eq!(date_for(0, 0).unwrap(), "2025-12-07");
        assert_eq!(date_for(52, 6).unwrap(), "2026-12-12")
    }
    #[test]
    fn rejects_bad_coordinates() {
        assert!(date_for(53, 0).is_err());
        assert!(date_for(0, 7).is_err())
    }
    #[test]
    fn validates_activity_summary() {
        assert!(summary("short").is_err());
        assert!(summary(&"x".repeat(501)).is_err());
        assert!(summary("Completed meaningful engineering work today.").is_ok())
    }
    #[test]
    fn json_string_escaping_round_trips() {
        let s = "quoted \"text\" and \\ path";
        assert_eq!(
            field(&format!("{{\"v\":{}}}", esc(s)), "v").as_deref(),
            Some(s)
        )
    }
    #[test]
    fn rejects_synthetic_records() {
        let l="{\"date\":\"2026-12-08\",\"timestamp\":\"2026-12-08T10:30:00Z\",\"actor\":\"dev\",\"summary\":\"Completed meaningful engineering work today.\",\"source\":\"workflow_dispatch\"}";
        assert!(validate_log(l).is_ok());
        assert!(validate_log(&l.replace("workflow_dispatch", "synthetic")).is_err());
        assert!(validate_log("{bad").is_err())
    }
}
