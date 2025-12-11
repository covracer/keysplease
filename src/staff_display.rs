use std::collections::HashMap;

/// ASCII staff display for musical notation
pub struct StaffDisplay {
    note_positions: HashMap<String, i8>,
}

impl StaffDisplay {
    pub fn new() -> Self {
        let mut note_positions = HashMap::new();

        // Map note names to staff line positions
        // 0 = middle line (B), positive = above, negative = below
        note_positions.insert("C1".to_string(), -6); // Below staff
        note_positions.insert("D1".to_string(), -5);
        note_positions.insert("E1".to_string(), -4);
        note_positions.insert("F1".to_string(), -3);
        note_positions.insert("G1".to_string(), -2);
        note_positions.insert("A1".to_string(), -1);
        note_positions.insert("B1".to_string(), 0); // Bottom line
        note_positions.insert("C2".to_string(), 1);
        note_positions.insert("D2".to_string(), 2); // Second line
        note_positions.insert("E2".to_string(), 3);
        note_positions.insert("F2".to_string(), 4); // Third line
        note_positions.insert("G2".to_string(), 5);
        note_positions.insert("A2".to_string(), 6); // Fourth line
        note_positions.insert("B2".to_string(), 7);
        note_positions.insert("C3".to_string(), 8); // Top line
        note_positions.insert("D3".to_string(), 9);
        note_positions.insert("E3".to_string(), 10); // Above staff

        StaffDisplay { note_positions }
    }

    /// Display a single line of music notation on ASCII staff
    pub fn display_line(&self, notes: &[&str]) {
        const STAFF_HEIGHT: usize = 15;
        const NOTE_WIDTH: usize = 4;

        // Create the staff grid
        let total_width = notes.len() * NOTE_WIDTH + 2; // +2 for margins
        let mut staff_grid = vec![vec![' '; total_width]; STAFF_HEIGHT];

        // Draw the staff lines (5 lines)
        let staff_lines = [2, 4, 6, 8, 10]; // Line positions in the grid
        for &line_pos in &staff_lines {
            for col in 1..total_width - 1 {
                staff_grid[line_pos][col] = '-';
            }
        }

        // Add clef symbol at the beginning
        staff_grid[6][0] = '𝄞'; // Treble clef (might not display properly in all terminals)

        // Place notes on the staff
        for (i, &note) in notes.iter().enumerate() {
            let col_pos = 1 + i * NOTE_WIDTH + 2; // Position for this note

            if note == "z" {
                // Rest symbol
                staff_grid[6][col_pos] = '𝄽';
            } else {
                let note_key = format!(
                    "{}{}",
                    note.to_uppercase().chars().next().unwrap(),
                    if note.chars().next().unwrap().is_lowercase() {
                        "2"
                    } else {
                        "1"
                    }
                );

                if let Some(&position) = self.note_positions.get(&note_key) {
                    let staff_row = 6 - position; // Convert to grid coordinates

                    if staff_row >= 0 && (staff_row as usize) < STAFF_HEIGHT {
                        // Place note head
                        staff_grid[staff_row as usize][col_pos] = '●';

                        // Add stem for notes not on middle line
                        if position != 2 {
                            // Not on middle line
                            if position > 2 {
                                // Stem goes down
                                for stem_row in (staff_row as usize + 1)
                                    ..std::cmp::min(staff_row as usize + 4, STAFF_HEIGHT)
                                {
                                    staff_grid[stem_row][col_pos] = '|';
                                }
                            } else {
                                // Stem goes up
                                for stem_row in std::cmp::max(0, staff_row as i8 - 3) as usize
                                    ..staff_row as usize
                                {
                                    staff_grid[stem_row][col_pos] = '|';
                                }
                            }
                        }

                        // Add ledger lines if needed
                        if staff_row < 2 || staff_row > 10 {
                            // Above or below staff
                            if staff_row % 2 == 0 {
                                // On a ledger line position
                                staff_grid[staff_row as usize][col_pos - 1] = '-';
                                staff_grid[staff_row as usize][col_pos + 1] = '-';
                            }
                        }
                    }
                }
            }
        }

        // Print the staff line by line
        for row in &staff_grid {
            let line: String = row.iter().collect();
            println!("{}", line.trim_end());
        }
        println!(); // Empty line after staff
    }

    /// Display multiple lines of music with pause between each
    pub fn display_lines_with_pause(&self, lines: &[Vec<&str>]) {
        for (i, line) in lines.iter().enumerate() {
            println!("♪ Measure {} ♪", i + 1);
            self.display_line(line);

            if i < lines.len() - 1 {
                println!("Press Enter for next measure...");
                let mut input = String::new();
                std::io::stdin().read_line(&mut input).unwrap();
            }
        }
    }

    /// Simple ASCII staff for basic display
    pub fn display_simple_staff(&self, notes: &[&str]) {
        println!("  ♪ Musical Staff ♪");
        println!("  ==================");
        println!();

        // Simple 5-line staff
        let staff_lines = [
            "  ________________________",
            "  |  |  |  |  |  |  |  |  ",
            "  ________________________",
            "  |  |  |  |  |  |  |  |  ",
            "  ________________________",
            "  |  |  |  |  |  |  |  |  ",
            "  ________________________",
            "  |  |  |  |  |  |  |  |  ",
            "  ________________________",
        ];

        for line in &staff_lines {
            println!("{}", line);
        }

        // Display note names below
        print!("    ");
        for note in notes {
            print!("{:<3} ", note);
        }
        println!();
        println!();
    }
}

/// Demo function to show staff display capabilities
pub fn demo_staff_display() {
    let staff = StaffDisplay::new();

    println!("🎼 ASCII Staff Display Demo");
    println!("============================");
    println!();

    // Demo with simple scale
    let c_scale = vec!["C", "D", "E", "F", "G", "A", "B", "c"];
    println!("C Major Scale:");
    staff.display_simple_staff(&c_scale);

    // Demo with Christmas tree notes
    let christmas_tree_measures = vec![
        vec!["D", "G", "G", "A"],
        vec!["B", "B", "B", "B"],
        vec!["A", "c", "F", "G"],
        vec!["z", "d", "e", "d"],
    ];

    println!("O Christmas Tree (first few measures):");
    println!("Press Enter to see each measure...");
    let mut input = String::new();
    std::io::stdin().read_line(&mut input).unwrap();

    staff.display_lines_with_pause(&christmas_tree_measures);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_staff_display_creation() {
        let staff = StaffDisplay::new();
        assert!(staff.note_positions.contains_key("C1"));
        assert!(staff.note_positions.contains_key("G2"));
    }

    #[test]
    fn test_note_positions() {
        let staff = StaffDisplay::new();
        assert_eq!(staff.note_positions.get("B1"), Some(&0)); // Bottom line
        assert_eq!(staff.note_positions.get("C3"), Some(&8)); // Top line
    }
}
