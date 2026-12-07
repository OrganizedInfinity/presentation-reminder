/// Maximum accepted CSV size in bytes (1 MiB).
pub const MAX_BYTES: usize = 1024 * 1024;

/// Maximum number of accepted presentation rows.
pub const MAX_ROWS: usize = 500;

const BOM: &[u8] = &[0xEF, 0xBB, 0xBF];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CsvEntry {
    pub who: String,
    pub theme: String,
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
    #[error("CSV parse error: {0}")]
    Parse(String),
}

/// Parse raw CSV bytes. Header must be `who;theme` (case-insensitive, may be
/// preceded by a UTF-8 BOM). Empty/blank lines are skipped. Returns at least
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

    let who_header = headers.get(0).unwrap_or("").trim();
    let theme_header = headers.get(1).unwrap_or("").trim();

    if !who_header.eq_ignore_ascii_case("who") || !theme_header.eq_ignore_ascii_case("theme") {
        return Err(CsvError::MissingHeader);
    }

    let mut entries = Vec::new();

    for (index, record) in reader.records().enumerate() {
        let record = record.map_err(|err| CsvError::Parse(err.to_string()))?;

        let who = record.get(0).unwrap_or("").trim();
        let theme = record.get(1).unwrap_or("").trim();

        if who.is_empty() && theme.is_empty() {
            continue;
        }

        if who.is_empty() {
            let row = record
                .position()
                .map(|position| position.line() as usize)
                .unwrap_or(index + 2);
            return Err(CsvError::EmptyWho { row });
        }

        entries.push(CsvEntry {
            who: who.to_string(),
            theme: theme.to_string(),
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
                },
                CsvEntry {
                    who: "Carol".to_string(),
                    theme: "Async runtimes".to_string(),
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
                },
                CsvEntry {
                    who: "Bob".to_string(),
                    theme: "Go".to_string(),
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
    fn rejects_all_empty_rows() {
        let err = parse_str("who;theme\n\n   \n\n").unwrap_err();

        assert!(matches!(err, CsvError::Empty));
    }
}
