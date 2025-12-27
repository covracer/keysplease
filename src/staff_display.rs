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
    pub fn display_line(&self, notes: &[(&str, u8)]) {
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

        // Find eighth note groups for beaming
        let mut eighth_groups: Vec<(usize, usize)> = Vec::new();
        let mut group_start: Option<usize> = None;
        for (i, &(_, duration)) in notes.iter().enumerate() {
            if duration == 1 {
                if group_start.is_none() {
                    group_start = Some(i);
                }
            } else if let Some(start) = group_start {
                if i - start >= 2 {
                    eighth_groups.push((start, i - 1));
                }
                group_start = None;
            }
        }
        if let Some(start) = group_start {
            if notes.len() - start >= 2 {
                eighth_groups.push((start, notes.len() - 1));
            }
        }

        // Place notes on the staff
        for (i, &(note, duration)) in notes.iter().enumerate() {
            let col_pos = 1 + i * NOTE_WIDTH + 2; // Position for this note

            if note == "|" {
                // Bar line - draw vertical line through staff
                for row in 2..=10 {
                    staff_grid[row][col_pos] = '|';
                }
            } else if note == "z" {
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
                        // Place note head based on duration
                        let head = match duration {
                            1 => '●',     // eighth (filled)
                            2 => '●',     // quarter (filled)
                            4 | 6 => '○', // half/dotted half (open)
                            8 => '○',     // whole (open, no stem)
                            _ => '●',
                        };
                        staff_grid[staff_row as usize][col_pos] = head;

                        // Add stem for notes (not whole notes)
                        if duration < 8 && position != 2 {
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
                            // Add flag for eighth notes (only if not beamed)
                            if duration == 1 {
                                let in_beam = eighth_groups.iter().any(|&(s, e)| i >= s && i <= e);
                                if !in_beam {
                                    if position > 2 {
                                        let flag_row =
                                            std::cmp::min(staff_row as usize + 3, STAFF_HEIGHT - 1);
                                        staff_grid[flag_row][col_pos + 1] = '\\';
                                    } else {
                                        let flag_row =
                                            std::cmp::max(0, staff_row as i8 - 3) as usize;
                                        staff_grid[flag_row][col_pos + 1] = '\\';
                                    }
                                }
                            }
                        }

                        // Add ledger lines if needed
                        if staff_row < 2 || staff_row > 10 {
                            if staff_row % 2 == 0 {
                                staff_grid[staff_row as usize][col_pos - 1] = '-';
                                staff_grid[staff_row as usize][col_pos + 1] = '-';
                            }
                        }
                    }
                }
            }
        }

        // Draw beams for eighth note groups
        for &(start, end) in &eighth_groups {
            let start_col = 1 + start * NOTE_WIDTH + 2;
            let end_col = 1 + end * NOTE_WIDTH + 2;
            // Find beam row from highest stem top in group
            let mut beam_row = STAFF_HEIGHT;
            for idx in start..=end {
                let col = 1 + idx * NOTE_WIDTH + 2;
                for row in 0..STAFF_HEIGHT {
                    if staff_grid[row][col] == '|' {
                        beam_row = std::cmp::min(beam_row, row);
                        break;
                    }
                }
            }
            if beam_row < STAFF_HEIGHT {
                for col in start_col..=end_col {
                    if staff_grid[beam_row][col] == ' ' || staff_grid[beam_row][col] == '-' {
                        staff_grid[beam_row][col] = '=';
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
