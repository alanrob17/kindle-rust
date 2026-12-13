use std::fs;
use std::path::Path;

/// Reads a Kindle directory listing file, matching .NET `File.ReadLines` behavior.
pub fn process_text_file(file_path: &Path) -> Vec<String> {
    if !file_path.is_file() {
        println!("{} doesn't exist!", file_path.display());
        return Vec::new();
    }

    let Ok(bytes) = fs::read(file_path) else {
        return Vec::new();
    };

    decode_text(&bytes)
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(str::to_string)
        .collect()
}

fn decode_text(bytes: &[u8]) -> String {
    if let Some(rest) = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]) {
        String::from_utf8_lossy(rest).into_owned()
    } else if let Some(rest) = bytes.strip_prefix(&[0xFF, 0xFE]) {
        let units: Vec<u16> = rest
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        String::from_utf16_lossy(&units)
    } else if let Some(rest) = bytes.strip_prefix(&[0xFE, 0xFF]) {
        let units: Vec<u16> = rest
            .chunks_exact(2)
            .map(|c| u16::from_be_bytes([c[0], c[1]]))
            .collect();
        String::from_utf16_lossy(&units)
    } else {
        String::from_utf8_lossy(bytes).into_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn unique_temp_path(name: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system time before unix epoch")
            .as_nanos();
        std::env::temp_dir().join(format!("kindle_rust_test_{name}_{nanos}.txt"))
    }

    #[test]
    fn missing_file_returns_empty_vec() {
        let path = unique_temp_path("missing");
        assert!(process_text_file(&path).is_empty());
    }

    #[test]
    fn strips_blank_and_whitespace_lines() {
        let path = unique_temp_path("whitespace");
        fs::write(&path, "line1\r\n   \r\n\t\nline2\n").unwrap();
        let lines = process_text_file(&path);
        let _ = fs::remove_file(&path);
        assert_eq!(lines, vec!["line1", "line2"]);
    }

    #[test]
    fn strips_utf8_bom() {
        let path = unique_temp_path("utf8_bom");
        let mut content = vec![0xEF, 0xBB, 0xBF];
        content.extend_from_slice(b"L:\\Documents\\Book.azw3\r\n");
        fs::write(&path, content).unwrap();
        let lines = process_text_file(&path);
        let _ = fs::remove_file(&path);
        assert_eq!(lines, vec!["L:\\Documents\\Book.azw3"]);
    }

    #[test]
    fn handles_utf16_le_bom() {
        let path = unique_temp_path("utf16_le");
        let mut content = vec![0xFF, 0xFE];
        for unit in "L:\\Documents\\Book.sdr\r\n".encode_utf16() {
            content.extend_from_slice(&unit.to_le_bytes());
        }
        fs::write(&path, content).unwrap();
        let lines = process_text_file(&path);
        let _ = fs::remove_file(&path);
        assert_eq!(lines, vec!["L:\\Documents\\Book.sdr"]);
    }

    #[test]
    fn handles_invalid_utf8_without_panicking() {
        let path = unique_temp_path("invalid_utf8");
        fs::write(&path, b"L:\\Documents\\Caf\xFF.mobi\n").unwrap();
        let lines = process_text_file(&path);
        let _ = fs::remove_file(&path);
        assert_eq!(lines.len(), 1);
        assert!(lines[0].contains('\u{FFFD}'));
    }
}
