/// Cleans raw directory listing lines by stripping leading `<drive>:\Documents\`
/// and excluding `Downloads`, `.cache`, and `dictionary` entries.
pub fn clean_files(lines: Vec<String>) -> Vec<String> {
    lines
        .into_iter()
        .map(|line| strip_documents_prefix(&line).to_string())
        .filter(|line| {
            let lower = line.to_ascii_lowercase();
            !lower.contains("downloads")
                && !lower.contains(".cache")
                && !lower.contains("dictionary")
        })
        .collect()
}

/// Extracts sorted book names (without `.mobi`/`.azw3` extensions).
pub fn process_books(lines: &[String]) -> Vec<String> {
    let mut books: Vec<String> = lines
        .iter()
        .filter(|line| {
            ends_with_ascii_ignore_case(line, ".mobi") || ends_with_ascii_ignore_case(line, ".azw3")
        })
        .map(|book| {
            let without_mobi = replace_ascii_ignore_case(book, ".mobi");
            replace_ascii_ignore_case(&without_mobi, ".azw3")
        })
        .collect();

    sort_case_insensitive(&mut books);
    books
}

/// Extracts sorted `.sdr` folder names (excluding `My Clippings.sdr`).
pub fn process_folders(lines: &[String]) -> Vec<String> {
    let mut folders: Vec<String> = lines
        .iter()
        .filter(|line| {
            ends_with_ascii_ignore_case(line, ".sdr")
                && !line.eq_ignore_ascii_case("My Clippings.sdr")
        })
        .map(|folder| replace_ascii_ignore_case(folder, ".sdr"))
        .collect();

    sort_case_insensitive(&mut folders);
    folders
}

/// Returns folders that do not match any book after stripping `_<GUID>` for comparison.
pub fn get_delete_folders(books: &[String], folders: &[String]) -> Vec<String> {
    folders
        .iter()
        .filter(|folder| !is_book_folder(books, &remove_guid_and_underscore(folder)))
        .cloned()
        .collect()
}

fn strip_documents_prefix(line: &str) -> &str {
    let bytes = line.as_bytes();
    if bytes.len() >= 13 && bytes[0].is_ascii_alphabetic() && &bytes[1..13] == b":\\Documents\\" {
        &line[13..]
    } else {
        line
    }
}

fn is_book_folder(books: &[String], folder: &str) -> bool {
    let needle = folder.to_lowercase();
    books
        .iter()
        .any(|book| book.to_lowercase().contains(&needle))
}

fn remove_guid_and_underscore(input: &str) -> String {
    const GUID_LEN: usize = 37;
    let bytes = input.as_bytes();
    if bytes.len() < GUID_LEN {
        return input.trim().to_string();
    }

    let mut result = String::with_capacity(input.len());
    let mut last = 0;
    let mut i = 0;

    while i + GUID_LEN <= bytes.len() {
        if is_guid_with_underscore(&bytes[i..i + GUID_LEN]) {
            result.push_str(&input[last..i]);
            i += GUID_LEN;
            last = i;
        } else {
            i += 1;
        }
    }

    result.push_str(&input[last..]);
    result.trim().to_string()
}

fn is_guid_with_underscore(s: &[u8]) -> bool {
    s.len() == 37
        && s[0] == b'_'
        && s[1..9].iter().all(u8::is_ascii_hexdigit)
        && s[9] == b'-'
        && s[10..14].iter().all(u8::is_ascii_hexdigit)
        && s[14] == b'-'
        && s[15..19].iter().all(u8::is_ascii_hexdigit)
        && s[19] == b'-'
        && s[20..24].iter().all(u8::is_ascii_hexdigit)
        && s[24] == b'-'
        && s[25..37].iter().all(u8::is_ascii_hexdigit)
}

fn replace_ascii_ignore_case(input: &str, pattern: &str) -> String {
    debug_assert!(pattern.is_ascii() && !pattern.is_empty());
    let bytes = input.as_bytes();
    let pat = pattern.as_bytes();
    if bytes.len() < pat.len() {
        return input.to_string();
    }

    let mut result = String::with_capacity(input.len());
    let mut last = 0;
    let mut i = 0;

    while i + pat.len() <= bytes.len() {
        if bytes[i..i + pat.len()].eq_ignore_ascii_case(pat) {
            result.push_str(&input[last..i]);
            i += pat.len();
            last = i;
        } else {
            i += 1;
        }
    }

    result.push_str(&input[last..]);
    result
}

fn ends_with_ascii_ignore_case(input: &str, suffix: &str) -> bool {
    let bytes = input.as_bytes();
    let suf = suffix.as_bytes();
    bytes.len() >= suf.len() && bytes[bytes.len() - suf.len()..].eq_ignore_ascii_case(suf)
}

fn sort_case_insensitive(items: &mut [String]) {
    items.sort_by(|a, b| a.to_lowercase().cmp(&b.to_lowercase()).then_with(|| a.cmp(b)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clean_files_strips_case_sensitive_documents_prefix_and_excludes_special_entries() {
        let input = vec![
            r"L:\Documents\Aurora.azw3".to_string(),
            r"c:\Documents\Dune.mobi".to_string(),
            r"L:\documents\LowerCase.sdr".to_string(),
            r"L:\Documents\Downloads\Temp.mobi".to_string(),
            r"L:\Documents\.CACHE\item.sdr".to_string(),
            r"L:\Documents\My Dictionary.azw3".to_string(),
            r"L:\Documents\dictionaries".to_string(),
        ];

        let cleaned = clean_files(input);
        assert_eq!(
            cleaned,
            vec![
                "Aurora.azw3",
                "Dune.mobi",
                r"L:\documents\LowerCase.sdr",
                "dictionaries",
            ]
        );
    }

    #[test]
    fn process_books_filters_strips_all_occurrences_and_sorts() {
        let input = vec![
            "zebra.AZW3".to_string(),
            "alpha.mobi.MOBI".to_string(),
            "notes.txt".to_string(),
            "folder.sdr".to_string(),
        ];

        let books = process_books(&input);
        assert_eq!(books, vec!["alpha", "zebra"]);
    }

    #[test]
    fn process_folders_excludes_my_clippings_case_insensitively() {
        let input = vec![
            "My Clippings.sdr".to_string(),
            "my clippings.SDR".to_string(),
            "Book One.sdr".to_string(),
            "Book Two.SDR".to_string(),
            "Book One.azw3".to_string(),
        ];

        let folders = process_folders(&input);
        assert_eq!(folders, vec!["Book One", "Book Two"]);
    }

    #[test]
    fn remove_guid_and_underscore_handles_multiple_invalid_and_unicode() {
        assert_eq!(
            remove_guid_and_underscore("  Songs_1dfee1b0-1951-49a3-ac24-96823a7a38d9  "),
            "Songs"
        );
        assert_eq!(
            remove_guid_and_underscore(
                "Café_1dfee1b0-1951-49a3-ac24-96823a7a38d9_2d262ef2-f719-4ac6-b762-9e8a2f1ff21a"
            ),
            "Café"
        );
        assert_eq!(
            remove_guid_and_underscore("NotAGuid_1dfee1b0-1951-49a3-ac24-96823a7a38dZ"),
            "NotAGuid_1dfee1b0-1951-49a3-ac24-96823a7a38dZ"
        );
    }

    #[test]
    fn get_delete_folders_matches_without_guid_and_preserves_guid_in_output() {
        let books = vec!["Red Sky Mourning_2d262ef2-f719-4ac6-b762-9e8a2f1ff21a".to_string()];
        let folders = vec![
            "red sky mourning_2d262ef2-f719-4ac6-b762-9e8a2f1ff21a".to_string(),
            "Songs From the Firefront_1dfee1b0-1951-49a3-ac24-96823a7a38d9".to_string(),
        ];

        let to_delete = get_delete_folders(&books, &folders);
        assert_eq!(
            to_delete,
            vec!["Songs From the Firefront_1dfee1b0-1951-49a3-ac24-96823a7a38d9"]
        );
    }

    #[test]
    fn get_delete_folders_with_empty_books_returns_all_folders() {
        let folders = vec!["Orphan One".to_string(), "Orphan Two".to_string()];
        assert_eq!(get_delete_folders(&[], &folders), folders);
    }
}
