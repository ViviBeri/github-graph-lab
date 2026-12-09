use std::{
    collections::{BTreeMap, HashSet},
    env,
    fs::{self, OpenOptions},
    io::Write,
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

const START_DAYS: i64 = 20_429; // 2025-12-07
const LAST_OFFSET: i64 = 370;

fn date_from_days(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let mut year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = mp + if mp < 10 { 3 } else { -9 };
    year += i64::from(month <= 2);
    (year, month, day)
}

fn ordinal(year: i64, month: i64, day: i64) -> i64 {
    let y = year - i64::from(month <= 2);
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = month + if month > 2 { -3 } else { 9 };
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn date_text(days: i64) -> String {
    let (year, month, day) = date_from_days(days);
    format!("{year:04}-{month:02}-{day:02}")
}

fn valid_date(value: &str) -> bool {
    let parts: Vec<_> = value.split('-').collect();
    if parts.len() != 3 {
        return false;
    }
    let parsed = (
        parts[0].parse::<i64>(),
        parts[1].parse::<i64>(),
        parts[2].parse::<i64>(),
    );
    if let (Ok(y), Ok(m), Ok(d)) = parsed {
        if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
            return false;
        }
        let days = ordinal(y, m, d);
        return date_text(days) == value;
    }
    false
}

fn date_for(x: usize, y: usize) -> Result<String, String> {
    if x > 52 {
        return Err("x must be an integer from 0 to 52.".into());
    }
    if y > 6 {
        return Err("y must be an integer from 0 to 6.".into());
    }
    let offset = (x * 7 + y) as i64;
    if offset > LAST_OFFSET {
        return Err("Square is outside the configured date range.".into());
    }
    Ok(date_text(START_DAYS + offset))
}

fn summary(value: &str) -> Result<String, String> {
    let value = value.trim();
    let length = value.chars().count();
    if !(20..=500).contains(&length) {
        return Err("Activity summary must contain 20–500 characters.".into());
    }
    if value
        .chars()
        .any(|c| c.is_control() && c != '\n' && c != '\r' && c != '\t')
    {
        return Err("Activity summary contains invalid control characters.".into());
    }
    Ok(value.to_owned())
}

fn json_escape(value: &str) -> String {
    let mut out = String::from("\"");
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn parse_json_string(input: &str, cursor: &mut usize) -> Result<String, String> {
    let bytes = input.as_bytes();
    if bytes.get(*cursor) != Some(&b'"') {
        return Err("Expected JSON string.".into());
    }
    *cursor += 1;
    let mut out = String::new();
    while *cursor < bytes.len() {
        let ch = input[*cursor..]
            .chars()
            .next()
            .ok_or("Invalid UTF-8 boundary.")?;
        *cursor += ch.len_utf8();
        match ch {
            '"' => return Ok(out),
            '\\' => {
                let escaped = *bytes.get(*cursor).ok_or("Incomplete JSON escape.")?;
                *cursor += 1;
                match escaped {
                    b'"' => out.push('"'),
                    b'\\' => out.push('\\'),
                    b'/' => out.push('/'),
                    b'b' => out.push('\u{0008}'),
                    b'f' => out.push('\u{000c}'),
                    b'n' => out.push('\n'),
                    b'r' => out.push('\r'),
                    b't' => out.push('\t'),
                    b'u' => {
                        let end = cursor.checked_add(4).ok_or("Invalid JSON escape.")?;
                        let hex = input
                            .get(*cursor..end)
                            .ok_or("Incomplete Unicode escape.")?;
                        let first =
                            u16::from_str_radix(hex, 16).map_err(|_| "Invalid Unicode escape.")?;
                        *cursor = end;
                        let code = if (0xD800..=0xDBFF).contains(&first) {
                            let escape_end = cursor.checked_add(2).ok_or("Invalid JSON escape.")?;
                            if input.get(*cursor..escape_end) != Some(r#"\u"#) {
                                return Err("Invalid Unicode surrogate pair.".into());
                            }
                            *cursor = escape_end;
                            let low_end = cursor.checked_add(4).ok_or("Invalid JSON escape.")?;
                            let low_hex = input
                                .get(*cursor..low_end)
                                .ok_or("Incomplete Unicode surrogate pair.")?;
                            let second = u16::from_str_radix(low_hex, 16)
                                .map_err(|_| "Invalid Unicode escape.")?;
                            if !(0xDC00..=0xDFFF).contains(&second) {
                                return Err("Invalid Unicode surrogate pair.".into());
                            }
                            *cursor = low_end;
                            0x10000 + (((first as u32) - 0xD800) << 10) + ((second as u32) - 0xDC00)
                        } else if (0xDC00..=0xDFFF).contains(&first) {
                            return Err("Unexpected low Unicode surrogate.".into());
                        } else {
                            first as u32
                        };
                        let scalar = char::from_u32(code).ok_or("Invalid Unicode scalar.")?;
                        out.push(scalar);
                    }
                    _ => return Err("Invalid JSON escape.".into()),
                }
            }
            c if c.is_control() => return Err("Unescaped control character in JSON string.".into()),
            c => out.push(c),
        }
    }
    Err("Unterminated JSON string.".into())
}

fn parse_record(line: &str) -> Result<BTreeMap<String, String>, String> {
    let mut cursor = 0;
    let bytes = line.as_bytes();
    let skip_ws = |cursor: &mut usize| {
        while bytes.get(*cursor).is_some_and(u8::is_ascii_whitespace) {
            *cursor += 1;
        }
    };
    skip_ws(&mut cursor);
    if bytes.get(cursor) != Some(&b'{') {
        return Err("Expected JSON object.".into());
    }
    cursor += 1;
    let mut fields = BTreeMap::new();
    let mut after_comma = false;
    loop {
        skip_ws(&mut cursor);
        if bytes.get(cursor) == Some(&b'}') {
            if after_comma {
                return Err("Trailing comma in JSON object.".into());
            }
            cursor += 1;
            break;
        }
        let key = parse_json_string(line, &mut cursor)?;
        skip_ws(&mut cursor);
        if bytes.get(cursor) != Some(&b':') {
            return Err("Expected colon in JSON object.".into());
        }
        cursor += 1;
        skip_ws(&mut cursor);
        let value = parse_json_string(line, &mut cursor)?;
        if fields.insert(key, value).is_some() {
            return Err("Duplicate JSON field.".into());
        }
        skip_ws(&mut cursor);
        match bytes.get(cursor) {
            Some(&b',') => {
                cursor += 1;
                after_comma = true;
            }
            Some(&b'}') => {
                cursor += 1;
                break;
            }
            _ => return Err("Expected comma or closing brace.".into()),
        }
    }
    skip_ws(&mut cursor);
    if cursor != bytes.len() {
        return Err("Trailing content after JSON object.".into());
    }
    Ok(fields)
}

fn valid_timestamp(value: &str) -> bool {
    let Some((date, time)) = value.split_once('T') else {
        return false;
    };
    if !valid_date(date) {
        return false;
    }
    let Some(time) = time.strip_suffix('Z') else {
        return false;
    };
    let time = if let Some((whole, millis)) = time.split_once('.') {
        if millis.len() != 3 || !millis.chars().all(|c| c.is_ascii_digit()) {
            return false;
        }
        whole
    } else {
        time
    };
    let parts: Vec<_> = time.split(':').collect();
    if parts.len() != 3 {
        return false;
    }
    let (Ok(hour), Ok(minute), Ok(second)) = (
        parts[0].parse::<u32>(),
        parts[1].parse::<u32>(),
        parts[2].parse::<u32>(),
    ) else {
        return false;
    };
    hour < 24 && minute < 60 && second < 60
}

fn validate_log(content: &str) -> Result<(), String> {
    let mut seen_run_ids = HashSet::new();
    for (index, line) in content.lines().enumerate() {
        let line_number = index + 1;
        let record = parse_record(line)
            .map_err(|_| format!("Invalid activity record on line {line_number}."))?;
        let required = ["date", "timestamp", "actor", "summary", "source", "run_id"];
        if record.len() != required.len()
            || required.iter().any(|field| !record.contains_key(*field))
        {
            return Err(format!(
                "Missing or unexpected field on line {line_number}."
            ));
        }
        let date = &record["date"];
        let timestamp = &record["timestamp"];
        let actor = &record["actor"];
        let activity = &record["summary"];
        let source = &record["source"];
        let run_id = &record["run_id"];
        if !valid_timestamp(timestamp)
            || timestamp.get(..10) != Some(date.as_str())
            || !valid_date(date)
            || actor.trim().is_empty()
            || summary(activity).is_err()
            || source != "workflow_dispatch"
            || run_id.trim().is_empty()
            || !seen_run_ids.insert(run_id.clone())
        {
            return Err(format!(
                "Invalid or duplicate activity record on line {line_number}."
            ));
        }
    }
    Ok(())
}

fn log_activity() -> Result<(), String> {
    let activity =
        summary(&env::var("ACTIVITY_SUMMARY").map_err(|_| "ACTIVITY_SUMMARY is required.")?)?;
    let actor = env::var("GITHUB_ACTOR").map_err(|_| "GITHUB_ACTOR is required.")?;
    let run_id = env::var("GITHUB_RUN_ID").map_err(|_| "GITHUB_RUN_ID is required.")?;
    if actor.trim().is_empty() || run_id.trim().is_empty() {
        return Err("A valid actor and workflow run ID are required.".into());
    }

    let path = Path::new("activity-log.jsonl");
    let existing = match fs::read_to_string(path) {
        Ok(content) => content,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(error) => return Err(error.to_string()),
    };
    validate_log(&existing)?;
    for line in existing.lines() {
        let record = parse_record(line)?;
        if record.get("run_id").is_some_and(|value| value == &run_id) {
            println!("Workflow run {run_id} was already recorded; skipping duplicate.");
            return Ok(());
        }
    }

    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_secs() as i64;
    let day = seconds.div_euclid(86_400);
    let remainder = seconds.rem_euclid(86_400);
    let date = date_text(day);
    let timestamp = format!(
        "{date}T{:02}:{:02}:{:02}Z",
        remainder / 3600,
        (remainder % 3600) / 60,
        remainder % 60
    );
    let line = format!(
        "{{\"date\":{},\"timestamp\":{},\"actor\":{},\"summary\":{},\"source\":\"workflow_dispatch\",\"run_id\":{}}}\n",
        json_escape(&date), json_escape(&timestamp), json_escape(actor.trim()), json_escape(&activity), json_escape(&run_id)
    );
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|e| e.to_string())?;
    file.write_all(line.as_bytes()).map_err(|e| e.to_string())?;
    println!("Prepared genuine activity record for {date}.");
    Ok(())
}

fn preview_count(count: usize) -> Result<(), String> {
    if count == 0 || count > 371 {
        return Err("n must be between 1 and 371.".into());
    }
    println!("Contribution graph experiment\nMode: DRY RUN\nDate range: 2025-12-07 to 2026-12-12");
    for index in 0..count {
        let offset = if count == 1 {
            0
        } else {
            index * 370 / (count - 1)
        };
        let x = offset / 7;
        let y = offset % 7;
        let date = date_for(x, y)?;
        println!("[DRY RUN] {date} — Graph experiment {date} ({x},{y})");
    }
    println!("[DRY RUN] {count} commits planned. Nothing changed.");
    Ok(())
}

#[derive(Debug, PartialEq, Eq)]
enum Command {
    ActivityLog,
    PreviewCount(usize),
    Mark(usize, usize),
    ExamplePattern,
}

fn parse_args(args: &[String]) -> Result<Command, String> {
    if args.iter().any(|arg| arg == "--execute" || arg == "--push") {
        return Err(
            "Synthetic graph simulations are preview-only; --execute and --push are disabled."
                .into(),
        );
    }

    if args.is_empty() {
        return Ok(Command::PreviewCount(5));
    }

    if args[0] == "activity-log" {
        return if args.len() == 1 {
            Ok(Command::ActivityLog)
        } else {
            Err("The activity-log command does not accept arguments.".into())
        };
    }

    if args.len() != 1 {
        return Err("Choose exactly one preview mode.".into());
    }

    let arg = &args[0];
    if arg == "--example-pattern" {
        return Ok(Command::ExamplePattern);
    }
    if let Some(value) = arg.strip_prefix("--mark=") {
        let coordinates: Vec<_> = value.split(',').collect();
        if coordinates.len() != 2 {
            return Err("Use --mark=x,y.".into());
        }
        let x = coordinates[0]
            .parse()
            .map_err(|_| "x must be an integer from 0 to 52.")?;
        let y = coordinates[1]
            .parse()
            .map_err(|_| "y must be an integer from 0 to 6.")?;
        return Ok(Command::Mark(x, y));
    }
    if let Some(value) = arg.strip_prefix("--count=") {
        let count = value
            .parse::<usize>()
            .map_err(|_| "n must be a positive integer.")?;
        if count == 0 || count > 371 {
            return Err("n must be between 1 and 371.".into());
        }
        return Ok(Command::PreviewCount(count));
    }

    Err(format!("Unknown argument: {arg:?}."))
}

fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().skip(1).collect();
    match parse_args(&args)? {
        Command::ActivityLog => log_activity(),
        Command::PreviewCount(count) => preview_count(count),
        Command::Mark(x, y) => {
            let date = date_for(x, y)?;
            println!(
                "Contribution graph experiment\\nMode: DRY RUN\\nDate range: 2025-12-07 to 2026-12-12"
            );
            println!(
                "[DRY RUN] {date} — Graph experiment {date} ({x},{y})\\n[DRY RUN] 1 commits planned. Nothing changed."
            );
            Ok(())
        }
        Command::ExamplePattern => {
            println!(
                "Contribution graph experiment\\nMode: DRY RUN\\nDate range: 2025-12-07 to 2026-12-12"
            );
            for y in 0..7 {
                let x = y * 2;
                let date = date_for(x, y)?;
                println!("[DRY RUN] {date} — Graph experiment {date} ({x},{y})");
            }
            println!("[DRY RUN] 7 commits planned. Nothing changed.");
            Ok(())
        }
    }
}

fn main() {
    if let Err(error) = run() {
        eprintln!("ERROR: {error}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RECORD: &str = "{\"date\":\"2026-12-08\",\"timestamp\":\"2026-12-08T10:30:00Z\",\"actor\":\"dev\",\"summary\":\"Completed meaningful engineering work today.\",\"source\":\"workflow_dispatch\",\"run_id\":\"test-run\"}";

    #[test]
    fn parses_supported_commands_and_rejects_invalid_arguments() {
        assert_eq!(parse_args(&[]), Ok(Command::PreviewCount(5)));
        assert_eq!(
            parse_args(&["--count=8".into()]),
            Ok(Command::PreviewCount(8))
        );
        assert_eq!(parse_args(&["--mark=1,2".into()]), Ok(Command::Mark(1, 2)));
        assert_eq!(
            parse_args(&["--example-pattern".into()]),
            Ok(Command::ExamplePattern)
        );
        assert_eq!(
            parse_args(&["activity-log".into()]),
            Ok(Command::ActivityLog)
        );
        assert!(parse_args(&["--unknown".into()])
            .unwrap_err()
            .contains("Unknown argument"));
        assert!(parse_args(&["--count=5".into(), "--example-pattern".into()]).is_err());
        assert!(parse_args(&["activity-log".into(), "--count=2".into()]).is_err());
        assert!(parse_args(&["--mark=1,2,3".into()]).is_err());
        assert!(parse_args(&["--count=0".into()]).is_err());
        assert!(parse_args(&["--count=372".into()]).is_err());
    }

    #[test]
    fn escapes_control_characters_in_unknown_argument_errors() {
        let error = parse_args(&["--unknown\\nextra".into()]).unwrap_err();
        assert_eq!(error, "Unknown argument: \"--unknown\\nextra\".");
    }

    #[test]
    fn preserves_dedicated_synthetic_execution_diagnostic() {
        let message =
            "Synthetic graph simulations are preview-only; --execute and --push are disabled.";
        assert_eq!(parse_args(&["--execute".into()]).unwrap_err(), message);
        assert_eq!(parse_args(&["--push".into()]).unwrap_err(), message);
    }

    #[test]
    fn maps_grid_edges() {
        assert_eq!(date_for(0, 0).unwrap(), "2025-12-07");
        assert_eq!(date_for(52, 6).unwrap(), "2026-12-12");
    }
    #[test]
    fn rejects_bad_coordinates() {
        assert!(date_for(53, 0).is_err());
        assert!(date_for(0, 7).is_err());
    }
    #[test]
    fn validates_real_dates_and_timestamps() {
        assert!(valid_date("2026-02-28"));
        assert!(!valid_date("2026-02-30"));
        assert!(valid_timestamp("2026-12-08T10:30:00Z"));
        assert!(valid_timestamp("2026-12-08T10:30:00.000Z"));
        assert!(!valid_timestamp("2026-99-99T99:99:99Z"));
    }
    #[test]
    fn validates_activity_summary() {
        assert!(summary("short").is_err());
        assert!(summary(&"x".repeat(501)).is_err());
        assert!(summary("Completed meaningful engineering work today.").is_ok());
    }
    #[test]
    fn parses_complete_json_and_rejects_malformed_records() {
        assert!(parse_record(RECORD).is_ok());
        assert!(parse_record(&RECORD.replace("}", ",}")).is_err());
        assert!(parse_record(&format!("{RECORD} trailing")).is_err());
        assert!(parse_record(&RECORD.replace("dev", "dev\",\"actor\":\"attacker")).is_err());
    }
    #[test]
    fn validates_historical_millisecond_timestamps() {
        let legacy = RECORD.replace("10:30:00Z", "10:30:00.000Z");
        assert!(validate_log(&legacy).is_ok());
    }
    #[test]
    fn rejects_synthetic_and_impossible_records() {
        assert!(validate_log(RECORD).is_ok());
        assert!(validate_log(&RECORD.replace("workflow_dispatch", "synthetic")).is_err());
        assert!(validate_log(&RECORD.replace("2026-12-08", "2026-99-99")).is_err());
    }
    #[test]
    fn requires_run_id_and_rejects_duplicate_run_ids() {
        assert!(validate_log(RECORD).is_ok());
        let without_run_id = RECORD.replace(r#","run_id":"test-run""#, "");
        assert!(validate_log(&without_run_id).is_err());
        let duplicate = format!("{RECORD}\n{RECORD}");
        assert!(validate_log(&duplicate).is_err());
    }

    #[test]
    fn rejects_missing_extra_and_mismatched_fields() {
        let with_run_id = RECORD;
        assert!(validate_log(&with_run_id.replace(r#","actor":"dev""#, "")).is_err());
        assert!(validate_log(&with_run_id.replace("}", r#","unexpected":"value"}"#)).is_err());
        assert!(validate_log(
            &with_run_id.replace("2026-12-08T10:30:00Z", "2026-12-07T10:30:00Z",)
        )
        .is_err());
    }

    #[test]
    fn validates_timestamp_boundaries_and_rejects_offsets() {
        assert!(valid_timestamp("2024-02-29T23:59:59Z"));
        assert!(!valid_timestamp("2025-02-29T23:59:59Z"));
        assert!(!valid_timestamp("2026-12-08T24:00:00Z"));
        assert!(!valid_timestamp("2026-12-08T10:60:00Z"));
        assert!(!valid_timestamp("2026-12-08T10:30:60Z"));
        assert!(!valid_timestamp("2026-12-08T10:30:00+00:00"));
        assert!(!valid_timestamp("2026-12-08T10:30:00.0000Z"));
    }

    #[test]
    fn escapes_json_strings() {
        let value = "quoted \"text\" and \\ path";
        let line = format!("{{\"value\":{}}}", json_escape(value));
        assert_eq!(
            parse_record(&line)
                .unwrap()
                .get("value")
                .map(String::as_str),
            Some(value)
        );
    }
    #[test]
    fn parses_unicode_surrogate_pairs_and_rejects_invalid_pairs() {
        assert_eq!(
            parse_record(r#"{"value":"\uD83D\uDE00"}"#)
                .unwrap()
                .get("value")
                .map(String::as_str),
            Some("😀")
        );
        assert!(parse_record(r#"{"value":"\uD83D"}"#).is_err());
        assert!(parse_record(r#"{"value":"\uDE00"}"#).is_err());
        assert!(parse_record(r#"{"value":"\uD83D\u0041"}"#).is_err());
    }
}
