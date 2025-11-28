/// Module for reflowing text to fit within a maximum line width

/// Break text into lines at word boundaries, respecting max width
pub fn reflow_text(text: &str, max_width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut current_line = String::new();

    for word in text.split_whitespace() {
        if current_line.is_empty() {
            // First word on the line
            current_line.push_str(word);
        } else if current_line.len() + 1 + word.len() <= max_width {
            // Word fits on current line
            current_line.push(' ');
            current_line.push_str(word);
        } else {
            // Word doesn't fit, start new line
            lines.push(current_line.clone());
            current_line.clear();
            current_line.push_str(word);
        }
    }

    // Add the last line
    if !current_line.is_empty() {
        lines.push(current_line);
    }

    // Return at least one line (empty if input was empty)
    if lines.is_empty() {
        vec![String::new()]
    } else {
        lines
    }
}

/// Re-flow paragraphs to fit within the maximum line width
pub fn reflow_paragraphs(content: &str, max_width: usize) -> Vec<String> {
    let mut result = Vec::new();
    let mut current_paragraph = String::new();

    for line in content.lines() {
        let trimmed = line.trim();

        if trimmed.is_empty() {
            // End of paragraph - reflow and add to result
            if !current_paragraph.is_empty() {
                result.extend(reflow_text(&current_paragraph, max_width));
                current_paragraph.clear();
            }
            // Add the blank line
            result.push(String::new());
        } else {
            // Add to current paragraph
            if !current_paragraph.is_empty() {
                current_paragraph.push(' ');
            }
            current_paragraph.push_str(trimmed);
        }
    }

    // Don't forget the last paragraph
    if !current_paragraph.is_empty() {
        result.extend(reflow_text(&current_paragraph, max_width));
    }

    result
}

/// Calculate the new cursor position after reflowing text
///
/// Given:
/// - The original lines of a paragraph
/// - The cursor position (row, col) within those lines
/// - The reflowed lines
/// - The starting line number of the paragraph in the document
///
/// Returns: (new_row, new_col) for the cursor position
pub fn calculate_cursor_position_after_reflow(
    original_lines: &[String],
    cursor_row: usize,
    cursor_col: usize,
    reflowed_lines: &[String],
    para_start_line: usize,
) -> (usize, usize) {
    // Calculate character offset within the original paragraph
    let mut char_offset = 0;
    for (idx, line) in original_lines.iter().enumerate() {
        let line_num = para_start_line + idx;
        if line_num < cursor_row {
            char_offset += line.len() + 1; // +1 for space joining lines
        } else if line_num == cursor_row {
            char_offset += cursor_col.min(line.len());
            break;
        }
    }

    // Calculate new cursor position from character offset
    let mut remaining_offset = char_offset;
    let mut new_row = para_start_line;
    let mut new_col = 0;

    let mut found = false;
    for (idx, line) in reflowed_lines.iter().enumerate() {
        let line_len = line.len();

        // If we're within this line, we found our position
        if remaining_offset < line_len {
            new_row = para_start_line + idx;
            new_col = remaining_offset;
            found = true;
            break;
        }
        // If we're exactly at the end of this line AND there's a next line,
        // the cursor should be at the start of the next line (after the space)
        else if remaining_offset == line_len && idx + 1 < reflowed_lines.len() {
            new_row = para_start_line + idx + 1;
            new_col = 0;
            found = true;
            break;
        }
        // Otherwise we're exactly at the end of this line and it's the last line
        else if remaining_offset == line_len {
            new_row = para_start_line + idx;
            new_col = line_len;
            found = true;
            break;
        }

        // Account for the space between lines
        remaining_offset = remaining_offset.saturating_sub(line_len + 1);
    }

    // If we didn't find a position (e.g., cursor was after trailing whitespace),
    // clamp to the end of the last line
    if !found && !reflowed_lines.is_empty() {
        new_row = para_start_line + reflowed_lines.len() - 1;
        new_col = reflowed_lines.last().unwrap().len();
    }

    (new_row, new_col)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_reflow_text_simple() {
        let text = "This is a simple test";
        let result = reflow_text(text, 10);
        assert_eq!(result, vec!["This is a", "simple", "test"]);
    }

    #[test]
    fn test_reflow_text_exact_width() {
        // Line that's exactly max_width
        let text = "Hello world";
        let result = reflow_text(text, 11);
        assert_eq!(result, vec!["Hello world"]);
    }

    #[test]
    fn test_reflow_text_one_char_over() {
        // Adding one more char should wrap
        let text = "Hello world!";
        let result = reflow_text(text, 11);
        assert_eq!(result, vec!["Hello", "world!"]);
    }

    #[test]
    fn test_reflow_empty() {
        let result = reflow_text("", 10);
        assert_eq!(result, vec![""]);
    }

    #[test]
    fn test_reflow_single_long_word() {
        // Word longer than max_width just goes on its own line
        let result = reflow_text("supercalifragilisticexpialidocious", 10);
        assert_eq!(result, vec!["supercalifragilisticexpialidocious"]);
    }

    #[test]
    fn test_cursor_position_same_line() {
        let original = vec!["Hello world".to_string()];
        let reflowed = vec!["Hello".to_string(), "world".to_string()];

        // Cursor at position 3 in "Hello world" should stay at position 3 in "Hello"
        let (row, col) = calculate_cursor_position_after_reflow(&original, 0, 3, &reflowed, 0);
        assert_eq!((row, col), (0, 3));
    }

    #[test]
    fn test_cursor_position_crosses_line_boundary() {
        let original = vec!["Hello world".to_string()];
        let reflowed = vec!["Hello".to_string(), "world".to_string()];

        // Cursor at position 7 in "Hello world" (the 'o' in world)
        // After reflow: "Hello" (5 chars) + space (1) = offset 6 is start of "world"
        // So offset 7 should be position 1 in "world"
        let (row, col) = calculate_cursor_position_after_reflow(&original, 0, 7, &reflowed, 0);
        assert_eq!((row, col), (1, 1));
    }

    #[test]
    fn test_cursor_position_at_space_boundary() {
        let original = vec!["Hello world".to_string()];
        let reflowed = vec!["Hello".to_string(), "world".to_string()];

        // Cursor at position 5 in "Hello world" (right after "Hello", at the space)
        // This is exactly at line_len for "Hello"
        // Should move to start of next line (the 'w' in "world")
        let (row, col) = calculate_cursor_position_after_reflow(&original, 0, 5, &reflowed, 0);
        assert_eq!((row, col), (1, 0));
    }

    #[test]
    fn test_cursor_position_exact_line_width() {
        // This is the bug case: line exactly MAX_LINE_WIDTH, cursor at end, adding space
        let original = vec!["This is a line that is exactly fifty five ch".to_string()];
        let reflowed = vec![
            "This is a line that is exactly fifty five ch".to_string(),
        ];

        // Cursor at position 44 (end of line - last character)
        let (row, col) = calculate_cursor_position_after_reflow(&original, 0, 44, &reflowed, 0);
        assert_eq!((row, col), (0, 44));
    }

    #[test]
    fn test_cursor_position_at_line_wrap_boundary() {
        // This tests the actual bug: line is exactly 55 chars (MAX_LINE_WIDTH)
        // User types a space and word, causing wrap. Cursor should follow to new line.
        // "This line is fifty-five chars long exactly right!" = 51 chars
        // Add "here" = wraps
        let original = vec!["This line is fifty-five chars long exactly right!".to_string()];
        let reflowed = vec![
            "This line is fifty-five chars long exactly".to_string(),
            "right! here".to_string(),
        ];

        // Cursor was at end of original line (position 50, after '!')
        // After adding space + "here", cursor should be at end of "here" on line 2
        // char_offset = 50 -> after reflow, "right!" is 6 chars, so offset 50:
        // Line 1: "This line is fifty-five chars long exactly" (43 chars)
        // remaining after line 1: 50 - 43 - 1 (space) = 6
        // Line 2: position 6 would be after "right!" (6 chars), before space before "here"
        let (row, col) = calculate_cursor_position_after_reflow(&original, 0, 50, &reflowed, 0);
        assert_eq!((row, col), (1, 6));
    }

    #[test]
    fn test_reflow_single_line_exactly_55_chars_plus_space() {
        // THE ACTUAL BUG: Single-line paragraph, exactly 55 chars, user types space
        //
        // Create a line that's exactly 55 characters
        let line_55 = "A".repeat(55);
        assert_eq!(line_55.len(), 55);

        // User types a space at position 55 (end of line)
        // TextArea now contains a 56-char line
        let line_with_space = format!("{} ", line_55);
        assert_eq!(line_with_space.len(), 56);

        let original_lines = vec![line_with_space.clone()];

        // Cursor is at position 56 (after the space)
        let cursor_row = 0;
        let cursor_col = 56;

        // Reflow this 56-char line
        let reflowed = reflow_text(&line_with_space, 55);

        println!("Original: {:?} (len={})", original_lines, line_with_space.len());
        println!("Reflowed: {:?}", reflowed);

        // Calculate new cursor position
        let (new_row, new_col) = calculate_cursor_position_after_reflow(
            &original_lines,
            cursor_row,
            cursor_col,
            &reflowed,
            0,
        );

        println!("Cursor: ({}, {}) -> ({}, {})", cursor_row, cursor_col, new_row, new_col);

        // Cursor should be at position 56 in the reflowed text
        // Which should be near the end, NOT at (0, 0)
        assert!(new_row > 0 || new_col > 50,
            "BUG FOUND! Cursor jumped to ({}, {}) instead of staying near position 56",
            new_row, new_col);
    }

    #[test]
    fn test_cursor_position_with_para_start_offset() {
        let original = vec!["Hello world".to_string()];
        let reflowed = vec!["Hello".to_string(), "world".to_string()];

        // Same test as crosses_line_boundary but paragraph starts at line 5
        let (row, col) = calculate_cursor_position_after_reflow(&original, 5, 7, &reflowed, 5);
        assert_eq!((row, col), (6, 1));
    }

    #[test]
    fn test_reflow_paragraphs_multiple() {
        let content = "First paragraph here.\n\nSecond paragraph here.";
        let result = reflow_paragraphs(content, 15);
        assert_eq!(result, vec![
            "First paragraph",
            "here.",
            "",
            "Second",
            "paragraph here."
        ]);
    }

    #[test]
    fn test_reflow_paragraphs_preserves_blanks() {
        let content = "Para one\n\n\nPara two";
        let result = reflow_paragraphs(content, 20);
        assert_eq!(result, vec![
            "Para one",
            "",
            "",
            "Para two"
        ]);
    }

    // Property-based tests
    use proptest::prelude::*;

    const MAX_PROPTEST_LINE_WIDTH: usize = 2 * crate::app::MAX_LINE_WIDTH;

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(100_000))]

        #[test]
        fn prop_reflow_preserves_text(
            words in prop::collection::vec("[a-z]{1,15}", MAX_PROPTEST_LINE_WIDTH)
        ) {
            // Create a paragraph from words
            let text = words.join(" ");

            // Reflow it using the actual MAX_LINE_WIDTH
            let reflowed = reflow_text(&text, crate::app::MAX_LINE_WIDTH);

            // Text should be preserved (joining with spaces)
            let reflowed_text = reflowed.join(" ");
            prop_assert_eq!(&reflowed_text, &text);
        }

        #[test]
        fn prop_cursor_never_moves_backwards(
            words in prop::collection::vec("[a-z]{1,15}", MAX_PROPTEST_LINE_WIDTH),
            cursor_pos in 0usize..1000
        ) {
            // Create a paragraph from words
            let text = words.join(" ");
            if text.is_empty() {
                return Ok(());
            }

            let original_lines = vec![text.clone()];

            // Clamp cursor to valid position
            let cursor_col = cursor_pos.min(text.len());

            // Reflow the text using MAX_LINE_WIDTH
            let reflowed = reflow_text(&text, crate::app::MAX_LINE_WIDTH);

            // Calculate character offset in original
            let char_offset = cursor_col;

            // Calculate new cursor position
            let (new_row, new_col) = calculate_cursor_position_after_reflow(
                &original_lines,
                0, // cursor_row
                cursor_col,
                &reflowed,
                0, // para_start_line
            );

            // Calculate character offset in reflowed text
            let mut new_char_offset = 0;
            for (idx, line) in reflowed.iter().enumerate() {
                if idx < new_row {
                    new_char_offset += line.len() + 1; // +1 for space between lines
                } else if idx == new_row {
                    new_char_offset += new_col;
                    break;
                }
            }

            // Cursor should be at the same character offset (or very close due to rounding)
            // Allow off-by-one due to how we handle spaces between lines
            let diff = if new_char_offset > char_offset {
                new_char_offset - char_offset
            } else {
                char_offset - new_char_offset
            };

            prop_assert!(
                diff <= 1,
                "Cursor moved from offset {} to {}. Original text: {:?}, Reflowed: {:?}, cursor_col: {}, new position: ({}, {})",
                char_offset,
                new_char_offset,
                text,
                reflowed,
                cursor_col,
                new_row,
                new_col
            );
        }

        #[test]
        fn prop_multiline_cursor_preserves_offset(
            words in prop::collection::vec("[a-z]{1,15}", 10..200),
            cursor_row_offset in 0usize..10,
            cursor_col_offset in 0usize..100
        ) {
            // Create a paragraph from words
            let text = words.join(" ");
            if text.is_empty() {
                return Ok(());
            }

            // First reflow to create multi-line paragraph using MAX_LINE_WIDTH
            let first_reflow = reflow_text(&text, crate::app::MAX_LINE_WIDTH);
            if first_reflow.is_empty() {
                return Ok(());
            }

            // Pick a cursor position in the multi-line paragraph
            let cursor_row = cursor_row_offset % first_reflow.len();
            let cursor_col = cursor_col_offset.min(first_reflow[cursor_row].len());

            // Calculate character offset before second reflow
            let mut char_offset_before = 0;
            for (idx, line) in first_reflow.iter().enumerate() {
                if idx < cursor_row {
                    char_offset_before += line.len() + 1; // +1 for space
                } else if idx == cursor_row {
                    char_offset_before += cursor_col;
                    break;
                }
            }

            // Now reflow again with MAX_LINE_WIDTH (simulating typing that triggers reflow)
            let second_reflow = reflow_text(&text, crate::app::MAX_LINE_WIDTH);

            // Calculate new cursor position
            let (new_row, new_col) = calculate_cursor_position_after_reflow(
                &first_reflow,
                cursor_row,
                cursor_col,
                &second_reflow,
                0, // para_start_line
            );

            // Calculate character offset after reflow
            let mut char_offset_after = 0;
            for (idx, line) in second_reflow.iter().enumerate() {
                if idx < new_row {
                    char_offset_after += line.len() + 1;
                } else if idx == new_row {
                    char_offset_after += new_col;
                    break;
                }
            }

            // Character offset should be preserved (or very close)
            let diff = if char_offset_after > char_offset_before {
                char_offset_after - char_offset_before
            } else {
                char_offset_before - char_offset_after
            };

            prop_assert!(
                diff <= 1,
                "Multiline cursor moved from offset {} to {}.\nFirst reflow: {:?}\nSecond reflow: {:?}\ncursor: ({}, {}) -> ({}, {})",
                char_offset_before,
                char_offset_after,
                first_reflow,
                second_reflow,
                cursor_row,
                cursor_col,
                new_row,
                new_col
            );
        }
    }
}
