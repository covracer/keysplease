use std::env;

mod parse_abc;
mod staff_display;

#[derive(Debug, Clone)]
struct Note {
    pitch: String,
    duration: u8,
}

impl Note {
    fn symbol(&self) -> &'static str {
        match self.duration {
            1 => "♪",  // eighth
            2 => "♩",  // quarter
            4 => "𝅗𝅥",  // half
            6 => "𝅗𝅥.", // dotted half
            8 => "𝅝",  // whole
            _ => "●",
        }
    }
}

macro_rules! fmt {
    (21) => {
        "{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}"
    };
    (30) => {
        "{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}"
    };
    (27) => {
        "{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}"
    };
    (3) => {
        "{}{}{}"
    };
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 || args.len() > 3 {
        eprintln!("Usage: {} <song_basename> [+line_number]", args[0]);
        eprintln!("Example: {} jingle-bells", args[0]);
        eprintln!("Example: {} jingle-bells +2", args[0]);
        std::process::exit(1);
    }

    let song_basename = &args[1];
    let song_path = format!("songs/{}.abc", song_basename);
    let line_number = if args.len() == 3 {
        let arg = &args[2];
        if arg.starts_with('+') {
            arg[1..].parse::<usize>().ok()
        } else {
            arg.parse::<usize>().ok()
        }
    } else {
        None
    };

    match parse_abc::parse_sophisticated_abc(&song_path) {
        Ok(song_info) => display_song(&song_info, line_number),
        Err(e) => {
            eprintln!("Error: {}", e);
            std::process::exit(1);
        }
    }
}

fn display_song(info: &parse_abc::SimpleSongInfo, line_number: Option<usize>) {
    println!("🎵 Loading song: {}", info.title);
    println!("================================");
    println!("📝 Title: {}", info.title);
    println!(
        "🎼 Key: {} | ⏱️ Meter: {} | 🎵 Notes: {}",
        info.key, info.meter, info.note_count
    );
    println!();

    let staff = staff_display::StaffDisplay::new();

    // Display specific line or all lines
    if let Some(target_line) = line_number {
        if target_line == 0 || target_line > info.expanded_music_lines.len() {
            eprintln!(
                "Error: Line {} not found. Song has {} expanded lines.",
                target_line,
                info.expanded_music_lines.len()
            );
            std::process::exit(1);
        }

        let i = target_line - 1; // Convert to 0-based index
        let music_line = &info.expanded_music_lines[i];

        println!("Line {}", i + 1);
        println!("ABC: {}", music_line);
        println!();

        // Extract notes from this specific line for staff display
        let line_notes = extract_notes_from_line(music_line);

        let line_note_refs: Vec<(&str, u8)> = line_notes
            .iter()
            .map(|n| (n.pitch.as_str(), n.duration))
            .collect();

        // Display staff (whole line)
        staff.display_line(&line_note_refs);

        // Display lyrics (whole line)
        if i < info.expanded_lyrics.len() {
            println!("Lyrics: {}", info.expanded_lyrics[i]);
        } else {
            print!("Lyrics: ");
            for _ in &line_notes {
                print!("la ");
            }
            println!();
        }
        println!();

        // Display keyboard (static)
        print_keyboard();
    } else {
        // Display each expanded ABC music line as a complete staff line
        for (i, music_line) in info.expanded_music_lines.iter().enumerate() {
            println!("Line {}", i + 1);
            println!("ABC: {}", music_line);
            println!();

            // Extract notes from this specific line for staff display
            let line_notes = extract_notes_from_line(music_line);
            let line_note_refs: Vec<(&str, u8)> = line_notes
                .iter()
                .map(|n| (n.pitch.as_str(), n.duration))
                .collect();

            // Display staff (whole line)
            staff.display_line(&line_note_refs);

            // Display lyrics (whole line)
            if i < info.expanded_lyrics.len() {
                println!("Lyrics: {}", info.expanded_lyrics[i]);
            } else {
                print!("Lyrics: ");
                for _ in &line_notes {
                    print!("la ");
                }
                println!();
            }
            println!();

            // Display keyboard (static)
            print_keyboard();

            if i < info.expanded_music_lines.len() - 1 {
                println!("Press Enter for next line...");
                let mut input = String::new();
                std::io::stdin().read_line(&mut input).unwrap();
                println!();
            }
        }
    }
}

fn extract_notes_from_line(line: &str) -> Vec<Note> {
    let mut notes = Vec::new();
    let mut chars = line.chars().peekable();

    while let Some(ch) = chars.next() {
        match ch {
            '"' => {
                // Skip chord symbols in quotes
                while let Some(next_ch) = chars.next() {
                    if next_ch == '"' {
                        break;
                    }
                }
            }
            'A'..='G' | 'a'..='g' => {
                // Handle octave indicators
                while let Some(&next_ch) = chars.peek() {
                    match next_ch {
                        '\'' | ',' => {
                            chars.next();
                        }
                        _ => break,
                    }
                }

                // Capture duration number
                let mut duration_str = String::new();
                while let Some(&next_ch) = chars.peek() {
                    match next_ch {
                        '0'..='9' => {
                            duration_str.push(chars.next().unwrap());
                        }
                        '>' | '<' => {
                            chars.next();
                        }
                        _ => break,
                    }
                }
                let duration = duration_str.parse::<u8>().unwrap_or(1);

                notes.push(Note {
                    pitch: ch.to_string(),
                    duration,
                });
            }
            'z' => {
                // Rest - capture duration
                let mut duration_str = String::new();
                while let Some(&next_ch) = chars.peek() {
                    match next_ch {
                        '0'..='9' => {
                            duration_str.push(chars.next().unwrap());
                        }
                        '>' | '<' => {
                            chars.next();
                        }
                        _ => break,
                    }
                }
                let duration = duration_str.parse::<u8>().unwrap_or(1);
                notes.push(Note {
                    pitch: "z".to_string(),
                    duration,
                });
            }
            '|' => {
                // Bar line
                notes.push(Note {
                    pitch: "|".to_string(),
                    duration: 0,
                });
            }
            '(' => {
                // Skip parenthetical chord symbols like (Em)
                while let Some(next_ch) = chars.next() {
                    if next_ch == ')' {
                        break;
                    }
                }
            }
            _ => {
                // Skip other characters
            }
        }
    }

    let display: Vec<String> = notes
        .iter()
        .map(|n| format!("{}{}", n.pitch, n.symbol()))
        .collect();
    println!("Debug - Parsed notes: {:?}", display);
    notes
}

fn print_keyboard() {
    const B: &str = "\x1b[30m█\x1b[0m";
    const W: &str = "\x1b[37m█\x1b[0m";
    const Y: &str = "\x1b[33m█\x1b[0m";

    println!(
        "   C# D#    F# G# A#    C# D#    F# G# A#    C# D#    F# G# A#    C# D#    F# G# A#   "
    );

    print!(
        fmt!(21),
        W, W, B, B, Y, B, B, W, W, Y, Y, B, B, W, B, B, Y, B, B, W, W
    );
    print!(
        fmt!(21),
        Y, Y, B, B, W, B, B, Y, Y, W, W, B, B, Y, B, B, W, B, B, Y, Y
    );
    print!(
        fmt!(21),
        W, W, B, B, Y, B, B, W, W, Y, Y, B, B, W, B, B, Y, B, B, W, W
    );
    print!(
        fmt!(21),
        Y, Y, B, B, W, B, B, Y, Y, W, W, B, B, Y, B, B, W, B, B, Y, Y
    );
    print!(fmt!(3), W, W, W);
    println!();

    print!(
        fmt!(30),
        W, W, W, Y, Y, Y, W, W, W, Y, Y, Y, W, W, W, Y, Y, Y, W, W, W, Y, Y, Y, W, W, W, Y, Y, Y
    );
    print!(
        fmt!(30),
        W, W, W, Y, Y, Y, W, W, W, Y, Y, Y, W, W, W, Y, Y, Y, W, W, W, Y, Y, Y, W, W, W, Y, Y, Y
    );
    print!(
        fmt!(27),
        W, W, W, Y, Y, Y, W, W, W, Y, Y, Y, W, W, W, Y, Y, Y, W, W, W, Y, Y, Y, W, W, W
    );
    println!();

    println!(
        " C  D  E  F  G  A  B  C  D  E  F  G  A  B  C  D  E  F  G  A  B  C  D  E  F  G  A  B  C "
    );
}
