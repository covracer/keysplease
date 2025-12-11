use abc_parser::datatypes::*;
use std::fs;

#[derive(Debug)]
pub struct SimpleSongInfo {
    pub title: String,
    pub key: String,
    pub meter: String,
    pub note_count: usize,
    pub notes: Vec<String>,
    pub lyrics: Vec<String>,
    pub music_lines: Vec<String>,
    pub expanded_music_lines: Vec<String>,
    pub expanded_lyrics: Vec<String>,
}

/// Simplifying wrapper that handles sophisticated ABC notation by preprocessing it
pub fn parse_sophisticated_abc(
    filepath: &str,
) -> Result<SimpleSongInfo, Box<dyn std::error::Error>> {
    let content = fs::read_to_string(filepath)?;

    // Extract basic info from headers before simplifying
    let title = extract_header_value(&content, 'T').unwrap_or("Unknown".to_string());
    let key = extract_header_value(&content, 'K').unwrap_or("C".to_string());
    let meter = extract_header_value(&content, 'M').unwrap_or("4/4".to_string());
    let lyrics = extract_lyrics(&content);
    let music_lines = extract_music_lines(&content);
    let (expanded_music_lines, expanded_lyrics) = expand_repeats(&music_lines, &lyrics);

    // Simplify the ABC notation to make it parseable
    let simplified = simplify_abc_notation(&content);

    // Parse the simplified version
    match abc_parser::abc::tune(&simplified) {
        Ok(tune) => {
            let note_count = count_notes_in_tune(&tune);
            let notes = extract_note_names(&tune);
            Ok(SimpleSongInfo {
                title,
                key,
                meter,
                note_count,
                notes,
                lyrics,
                music_lines,
                expanded_music_lines,
                expanded_lyrics,
            })
        }
        Err(e) => Err(Box::new(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            format!("Parse error: {:?}", e),
        ))),
    }
}

fn extract_header_value(content: &str, field_key: char) -> Option<String> {
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.len() >= 3
            && trimmed.chars().nth(0) == Some(field_key)
            && trimmed.chars().nth(1) == Some(':')
        {
            return Some(trimmed[2..].trim().to_string());
        }
    }
    None
}

fn extract_lyrics(content: &str) -> Vec<String> {
    let mut lyrics = Vec::new();
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("w:") {
            let lyric_line = trimmed[2..].trim().to_string();
            if !lyric_line.is_empty() {
                lyrics.push(lyric_line);
            }
        }
    }
    lyrics
}

fn extract_music_lines(content: &str) -> Vec<String> {
    let mut music_lines = Vec::new();
    let mut in_body = false;

    for line in content.lines() {
        let trimmed = line.trim();

        // Skip empty lines and comments
        if trimmed.is_empty() || trimmed.starts_with('%') || trimmed.starts_with("w:") {
            continue;
        }

        // Check if we're past the headers
        if !in_body && trimmed.len() >= 2 && trimmed.chars().nth(1) == Some(':') {
            if trimmed.starts_with('K') {
                in_body = true;
            }
        } else if in_body && !trimmed.starts_with("w:") {
            // This is a music line
            music_lines.push(trimmed.to_string());
        }
    }

    music_lines
}

fn expand_repeats(music_lines: &[String], lyrics: &[String]) -> (Vec<String>, Vec<String>) {
    let mut expanded_music = Vec::new();
    let mut expanded_lyrics = Vec::new();
    let mut lyric_index = 0;

    for music_line in music_lines {
        if music_line.contains(":|") {
            // This line has a repeat - add it twice with different lyrics
            let clean_line = music_line.replace(":|", "");

            // First time through
            expanded_music.push(clean_line.clone());
            if lyric_index < lyrics.len() {
                expanded_lyrics.push(lyrics[lyric_index].clone());
                lyric_index += 1;
            } else {
                expanded_lyrics.push("la la la".to_string());
            }

            // Second time (repeat)
            expanded_music.push(clean_line);
            if lyric_index < lyrics.len() {
                expanded_lyrics.push(lyrics[lyric_index].clone());
                lyric_index += 1;
            } else {
                expanded_lyrics.push("la la la".to_string());
            }
        } else {
            // Normal line - no repeat
            expanded_music.push(music_line.clone());
            if lyric_index < lyrics.len() {
                expanded_lyrics.push(lyrics[lyric_index].clone());
                lyric_index += 1;
            } else {
                expanded_lyrics.push("la la la".to_string());
            }
        }
    }

    (expanded_music, expanded_lyrics)
}

fn simplify_abc_notation(content: &str) -> String {
    let mut result = String::new();
    let mut in_body = false;

    for line in content.lines() {
        let trimmed = line.trim();

        // Skip empty lines and comments
        if trimmed.is_empty() || trimmed.starts_with('%') {
            continue;
        }

        // Handle header fields
        if !in_body && trimmed.len() >= 2 && trimmed.chars().nth(1) == Some(':') {
            match trimmed.chars().nth(0).unwrap() {
                'X' | 'T' | 'M' | 'L' | 'K' => {
                    result.push_str(trimmed);
                    result.push('\n');
                    if trimmed.starts_with('K') {
                        in_body = true;
                    }
                }
                _ => {} // Skip other headers like C:, Z:, Q:, w:
            }
        } else if in_body {
            // Simplify music notation
            let simplified_line = simplify_music_line(trimmed);
            if !simplified_line.is_empty() {
                result.push_str(&simplified_line);
                result.push('\n');
            }
        }
    }

    result
}

fn simplify_music_line(line: &str) -> String {
    let mut result = String::new();
    let mut chars = line.chars().peekable();

    while let Some(ch) = chars.next() {
        match ch {
            // Keep notes and basic symbols
            'A'..='G' | 'a'..='g' | 'z' => {
                result.push(ch);
                // Skip decorations and ties
                while let Some(&next_ch) = chars.peek() {
                    match next_ch {
                        '>' | '<' | '=' | '^' | '_' | '\'' | ',' => {
                            chars.next();
                        }
                        '0'..='9' => {
                            chars.next();
                            result.push(next_ch);
                        }
                        _ => break,
                    }
                }
                result.push(' '); // Add space for readability
            }
            // Keep bars and structural elements
            '|' | ':' | '[' | ']' => {
                result.push(ch);
                result.push(' ');
            }
            // Skip chord symbols in quotes
            '"' => {
                // Skip until closing quote
                while let Some(next_ch) = chars.next() {
                    if next_ch == '"' {
                        break;
                    }
                }
            }
            // Skip parentheses and their contents
            '(' => {
                while let Some(next_ch) = chars.next() {
                    if next_ch == ')' {
                        break;
                    }
                }
            }
            // Skip other complex notation
            _ => {}
        }
    }

    result.trim().to_string()
}

fn count_notes_in_tune(tune: &Tune) -> usize {
    let mut count = 0;
    if let Some(body) = &tune.body {
        for music_line in &body.music {
            for symbol in &music_line.symbols {
                if matches!(symbol, MusicSymbol::Note { .. }) {
                    count += 1;
                }
            }
        }
    }
    count
}

fn extract_note_names(tune: &Tune) -> Vec<String> {
    let mut notes = Vec::new();
    if let Some(body) = &tune.body {
        for music_line in &body.music {
            for symbol in &music_line.symbols {
                if let MusicSymbol::Note { note, octave, .. } = symbol {
                    let note_name = format!("{:?}{}", note, octave);
                    notes.push(note_name);
                }
            }
        }
    }
    notes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sophisticated_christmas_tree_parsing() {
        let result = parse_sophisticated_abc("songs/o-christmas-tree.abc");
        assert!(
            result.is_ok(),
            "Should parse sophisticated O Christmas Tree"
        );

        let info = result.unwrap();
        assert_eq!(info.title, "O Christmas Tree");
        assert_eq!(info.key, "G");
        assert_eq!(info.meter, "3/4");
        assert!(info.note_count > 0, "Should have parsed some notes");
        assert!(!info.notes.is_empty(), "Should have extracted note names");
    }
}
