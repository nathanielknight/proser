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

    for (idx, line) in reflowed_lines.iter().enumerate() {
        let line_len = line.len();

        // If we're within this line, we found our position
        if remaining_offset < line_len {
            new_row = para_start_line + idx;
            new_col = remaining_offset;
            break;
        }
        // If we're exactly at the end of this line AND there's a next line,
        // the cursor should be at the start of the next line (after the space)
        else if remaining_offset == line_len && idx + 1 < reflowed_lines.len() {
            new_row = para_start_line + idx + 1;
            new_col = 0;
            break;
        }
        // Otherwise we're exactly at the end of this line and it's the last line
        else if remaining_offset == line_len {
            new_row = para_start_line + idx;
            new_col = line_len;
            break;
        }

        // Account for the space between lines
        remaining_offset = remaining_offset.saturating_sub(line_len + 1);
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
}
