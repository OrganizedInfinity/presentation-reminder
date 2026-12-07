/// Maximum accepted CSV size in bytes (1 MiB).
pub const MAX_BYTES: usize = 1024 * 1024;

/// Maximum number of accepted presentation rows.
pub const MAX_ROWS: usize = 500;

const BOM: &[u8] = &[0xEF, 0xBB, 0xBF];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CsvEntry {
    pub who: String,
    pub theme: String,
    pub discord_ids: Vec<i64>,
}

#[derive(Debug, thiserror::Error)]
pub enum CsvError {
    #[error("the CSV file is empty")]
    Empty,
    #[error("the CSV must start with a `who;theme` header row")]
    MissingHeader,
    #[error("the CSV file is too large (max {} bytes)", MAX_BYTES)]
    TooLarge,
    #[error("the CSV has too many rows (max {})", MAX_ROWS)]
    TooManyRows,
    #[error("CSV row {row}: the `who` field is empty")]
    EmptyWho { row: usize },
    #[error("CSV row {row}: invalid Discord ID `{value}`")]
    InvalidDiscordId { row: usize, value: String },
    #[error("CSV parse error: {0}")]
    Parse(String),
}

/// Parse raw CSV bytes. Header must contain `who` and `theme` (case-insensitive,
/// may be preceded by a UTF-8 BOM). An optional `discord_ids` column accepts
/// comma-separated user IDs. Empty/blank lines are skipped. Returns at least
/// one entry, otherwise `CsvError::Empty`.
pub fn parse(bytes: &[u8]) -> Result<Vec<CsvEntry>, CsvError> {
    if bytes.len() > MAX_BYTES {
        return Err(CsvError::TooLarge);
    }

    let bytes = bytes.strip_prefix(BOM).unwrap_or(bytes);

    let mut reader = csv::ReaderBuilder::new()
        .delimiter(b';')
        .has_headers(true)
        .flexible(true)
        .from_reader(bytes);

    let headers = reader
        .headers()
        .map_err(|err| CsvError::Parse(err.to_string()))?
        .clone();

    let who_idx = header_index(&headers, "who").ok_or(CsvError::MissingHeader)?;
    let theme_idx = header_index(&headers, "theme").ok_or(CsvError::MissingHeader)?;
    let discord_idx = header_index(&headers, "discord_ids");

    let mut entries = Vec::new();

    for (index, record) in reader.records().enumerate() {
        let record = record.map_err(|err| CsvError::Parse(err.to_string()))?;

        let who = record.get(who_idx).unwrap_or("").trim();
        let theme = record.get(theme_idx).unwrap_or("").trim();
        let ids_raw = discord_idx
            .and_then(|idx| record.get(idx))
            .unwrap_or("")
            .trim();

        if who.is_empty() && theme.is_empty() && ids_raw.is_empty() {
            continue;
        }

        let row = record
            .position()
            .map(|position| position.line() as usize)
            .unwrap_or(index + 2);

        if who.is_empty() {
            return Err(CsvError::EmptyWho { row });
        }

        let discord_ids = parse_discord_ids(ids_raw)
            .map_err(|value| CsvError::InvalidDiscordId { row, value })?;

        entries.push(CsvEntry {
            who: who.to_string(),
            theme: theme.to_string(),
            discord_ids,
        });

        if entries.len() > MAX_ROWS {
            return Err(CsvError::TooManyRows);
        }
    }

    if entries.is_empty() {
        Err(CsvError::Empty)
    } else {
        Ok(entries)
    }
}

fn header_index(headers: &csv::StringRecord, name: &str) -> Option<usize> {
    headers
        .iter()
        .position(|header| header.trim().eq_ignore_ascii_case(name))
}

fn parse_discord_ids(raw: &str) -> Result<Vec<i64>, String> {
    let mut ids = Vec::new();
    for token in raw.split(|value: char| value == ',' || value.is_whitespace()) {
        let token = token.trim();
        if token.is_empty() {
            continue;
        }
        let cleaned = token
            .trim_start_matches("<@")
            .trim_start_matches('!')
            .trim_end_matches('>');
        let id = cleaned.parse::<u64>().map_err(|_| token.to_string())?;
        let id = i64::try_from(id).map_err(|_| token.to_string())?;
        if !ids.contains(&id) {
            ids.push(id);
        }
    }
    Ok(ids)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_str(input: &str) -> Result<Vec<CsvEntry>, CsvError> {
        parse(input.as_bytes())
    }

    #[test]
    fn parses_normal_file() {
        let entries =
            parse_str("who;theme\nAlice & Bob;Rust ownership\nCarol;Async runtimes\n").unwrap();

        assert_eq!(
            entries,
            vec![
                CsvEntry {
                    who: "Alice & Bob".to_string(),
                    theme: "Rust ownership".to_string(),
                    discord_ids: Vec::new(),
                },
                CsvEntry {
                    who: "Carol".to_string(),
                    theme: "Async runtimes".to_string(),
                    discord_ids: Vec::new(),
                },
            ]
        );
    }

    #[test]
    fn strips_utf8_bom() {
        let mut input = BOM.to_vec();
        input.extend_from_slice(b"who;theme\nAlice;Rust\n");

        let entries = parse(&input).unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].who, "Alice");
    }

    #[test]
    fn tolerates_crlf() {
        let entries = parse_str("who;theme\r\nAlice;Rust\r\nCarol;Go\r\n").unwrap();

        assert_eq!(entries.len(), 2);
        assert_eq!(entries[1].who, "Carol");
        assert_eq!(entries[1].theme, "Go");
    }

    #[test]
    fn accepts_case_insensitive_header() {
        let entries = parse_str("WHO;Theme\nAlice;Rust\n").unwrap();

        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].who, "Alice");
    }

    #[test]
    fn allows_semicolon_inside_quoted_who() {
        let entries = parse_str("who;theme\n\"Alice; Bob\";Rust\n").unwrap();

        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].who, "Alice; Bob");
        assert_eq!(entries[0].theme, "Rust");
    }

    #[test]
    fn allows_empty_or_missing_theme() {
        let entries = parse_str("who;theme\nCarol;\nDave\n").unwrap();

        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].who, "Carol");
        assert_eq!(entries[0].theme, "");
        assert_eq!(entries[1].who, "Dave");
        assert_eq!(entries[1].theme, "");
    }

    #[test]
    fn skips_blank_lines() {
        let entries = parse_str("who;theme\n\nAlice;Rust\n   \n\nBob;Go\n\n").unwrap();

        assert_eq!(
            entries,
            vec![
                CsvEntry {
                    who: "Alice".to_string(),
                    theme: "Rust".to_string(),
                    discord_ids: Vec::new(),
                },
                CsvEntry {
                    who: "Bob".to_string(),
                    theme: "Go".to_string(),
                    discord_ids: Vec::new(),
                },
            ]
        );
    }

    #[test]
    fn rejects_missing_header() {
        assert!(matches!(parse(b""), Err(CsvError::MissingHeader)));
    }

    #[test]
    fn rejects_wrong_header() {
        assert!(matches!(
            parse_str("name;theme\nAlice;Rust\n"),
            Err(CsvError::MissingHeader)
        ));
        assert!(matches!(
            parse_str("who\nAlice\n"),
            Err(CsvError::MissingHeader)
        ));
    }

    #[test]
    fn reports_empty_who_with_row_number() {
        let err = parse_str("who;theme\n;Rust ownership\n").unwrap_err();

        assert!(matches!(err, CsvError::EmptyWho { row: 2 }));
    }

    #[test]
    fn rejects_too_many_rows() {
        let mut input = String::from("who;theme\n");
        for i in 0..=MAX_ROWS {
            input.push_str(&format!("Person {i};Theme {i}\n"));
        }

        assert!(matches!(parse_str(&input), Err(CsvError::TooManyRows)));
    }

    #[test]
    fn rejects_oversized_input() {
        let input = vec![b'a'; MAX_BYTES + 1];

        assert!(matches!(parse(&input), Err(CsvError::TooLarge)));
    }

    #[test]
    fn parses_optional_discord_ids() {
        let entries =
            parse_str("who;theme;discord_ids\nAlice & Bob;Rust;123,456\nCarol;Go;<@!789> 1011\n")
                .unwrap();

        assert_eq!(entries[0].discord_ids, vec![123, 456]);
        assert_eq!(entries[1].discord_ids, vec![789, 1011]);
    }

    #[test]
    fn allows_reordered_discord_ids_header() {
        let entries = parse_str("theme;discord_ids;who\nRust;42;Alice\n").unwrap();

        assert_eq!(entries[0].who, "Alice");
        assert_eq!(entries[0].theme, "Rust");
        assert_eq!(entries[0].discord_ids, vec![42]);
    }

    #[test]
    fn rejects_invalid_discord_id() {
        let err = parse_str("who;theme;discord_ids\nAlice;Rust;not-an-id\n").unwrap_err();

        assert!(matches!(
            err,
            CsvError::InvalidDiscordId { row: 2, ref value } if value == "not-an-id"
        ));
    }

    #[test]
    fn rejects_all_empty_rows() {
        let err = parse_str("who;theme\n\n   \n\n").unwrap_err();

        assert!(matches!(err, CsvError::Empty));
    }
}
