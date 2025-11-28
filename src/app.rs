use std::fs;
use std::io::{self, Write};
use std::path::PathBuf;
use std::time::{Duration, Instant};
use tui_textarea::TextArea;

pub struct App<'a> {
    pub file_path: PathBuf,
    pub textarea: TextArea<'a>,
    pub should_quit: bool,
    pub dirty: bool,
    pub last_save: Instant,
    pub autosave_interval: Duration,
    pub show_save_indicator: bool,
    pub save_indicator_until: Option<Instant>,
    pub quit_warning: bool,
    pub scroll_offset: usize,
}

impl<'a> App<'a> {
    pub fn new(file_path: PathBuf) -> io::Result<Self> {
        let mut textarea = TextArea::default();

        // Try to load the file if it exists
        if file_path.exists() {
            let content = fs::read_to_string(&file_path)
                .map_err(|e| io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("Failed to read file as UTF-8: {}", e)
                ))?;

            // Re-flow paragraphs to fit the line width
            let reflowed_lines = reflow_paragraphs(&content);
            textarea = TextArea::from(reflowed_lines);
        } else {
            // Create parent directories if they don't exist
            if let Some(parent) = file_path.parent() {
                if !parent.exists() {
                    fs::create_dir_all(parent)?;
                }
            }
        }

        Ok(Self {
            file_path,
            textarea,
            should_quit: false,
            dirty: false,
            last_save: Instant::now(),
            autosave_interval: Duration::from_secs(10),
            show_save_indicator: false,
            save_indicator_until: None,
            quit_warning: false,
            scroll_offset: 0,
        })
    }

    pub fn save(&mut self) -> io::Result<()> {
        let content = self.textarea.lines().join("\n");

        // Write to a temporary file first, then rename for atomic save
        let tmp_path = self.file_path.with_extension("tmp");
        let mut file = fs::File::create(&tmp_path)?;
        file.write_all(content.as_bytes())?;
        file.sync_all()?;

        fs::rename(tmp_path, &self.file_path)?;

        self.dirty = false;
        self.last_save = Instant::now();
        self.show_save_indicator = true;
        self.save_indicator_until = Some(Instant::now() + Duration::from_secs(2));

        Ok(())
    }

    pub fn mark_dirty(&mut self) {
        self.dirty = true;
    }

    pub fn should_autosave(&self) -> bool {
        self.dirty && self.last_save.elapsed() >= self.autosave_interval
    }

    pub fn update_save_indicator(&mut self) {
        if let Some(until) = self.save_indicator_until {
            if Instant::now() > until {
                self.show_save_indicator = false;
                self.save_indicator_until = None;
            }
        }
    }

    pub fn word_count(&self) -> usize {
        self.textarea
            .lines()
            .iter()
            .flat_map(|line| line.split_whitespace())
            .count()
    }

    pub fn get_current_paragraph_index(&self) -> usize {
        let cursor_row = self.textarea.cursor().0;
        let lines = self.textarea.lines();

        let mut paragraph_index: usize = 0;
        let mut in_paragraph = false;

        for (idx, line) in lines.iter().enumerate() {
            if line.trim().is_empty() {
                in_paragraph = false;
            } else {
                if !in_paragraph {
                    in_paragraph = true;
                    if idx <= cursor_row {
                        paragraph_index += 1;
                    }
                }
            }

            if idx >= cursor_row {
                break;
            }
        }

        paragraph_index.saturating_sub(1)
    }

    pub fn get_paragraphs(&self) -> Vec<Paragraph<'_>> {
        let mut paragraphs = Vec::new();
        let lines = self.textarea.lines();
        let mut current_para = Vec::new();
        let mut start_line = 0;

        for (idx, line) in lines.iter().enumerate() {
            if line.trim().is_empty() {
                if !current_para.is_empty() {
                    paragraphs.push(Paragraph {
                        lines: current_para.clone(),
                        start_line,
                        end_line: idx - 1,
                    });
                    current_para.clear();
                }
            } else {
                if current_para.is_empty() {
                    start_line = idx;
                }
                current_para.push(line.as_str());
            }
        }

        // Don't forget the last paragraph
        if !current_para.is_empty() {
            paragraphs.push(Paragraph {
                lines: current_para,
                start_line,
                end_line: lines.len() - 1,
            });
        }

        paragraphs
    }

    pub fn request_quit(&mut self) {
        if self.dirty {
            self.quit_warning = true;
        } else {
            self.should_quit = true;
        }
    }

    pub fn confirm_quit(&mut self) {
        self.should_quit = true;
    }

    pub fn cancel_quit(&mut self) {
        self.quit_warning = false;
    }

    pub fn move_to_previous_paragraph(&mut self) {
        let paragraphs = self.get_paragraphs();
        let current_para_idx = self.get_current_paragraph_index();

        if current_para_idx > 0 {
            // Move to the start of the previous paragraph
            let prev_para = &paragraphs[current_para_idx - 1];
            self.textarea.move_cursor(tui_textarea::CursorMove::Jump(
                prev_para.start_line as u16,
                0,
            ));
        } else if !paragraphs.is_empty() {
            // Already at first paragraph, move to its start
            let first_para = &paragraphs[0];
            self.textarea.move_cursor(tui_textarea::CursorMove::Jump(
                first_para.start_line as u16,
                0,
            ));
        }
    }

    /// Adjust scroll offset to keep cursor visible within the viewport
    pub fn adjust_scroll(&mut self, viewport_height: usize) {
        let cursor_row = self.textarea.cursor().0;

        // Keep some padding lines above/below cursor when possible
        const SCROLL_PADDING: usize = 3;

        // If cursor is above the visible area, scroll up
        if cursor_row < self.scroll_offset + SCROLL_PADDING {
            self.scroll_offset = cursor_row.saturating_sub(SCROLL_PADDING);
        }

        // If cursor is below the visible area, scroll down
        if cursor_row >= self.scroll_offset + viewport_height.saturating_sub(SCROLL_PADDING) {
            self.scroll_offset = cursor_row
                .saturating_sub(viewport_height.saturating_sub(1).saturating_sub(SCROLL_PADDING));
        }
    }

    /// Reflow the current paragraph to fit within MAX_LINE_WIDTH
    /// Maintains cursor position based on character offset within the paragraph
    pub fn reflow_current_paragraph(&mut self) {
        const MAX_LINE_WIDTH: usize = 55;

        // Extract all needed data before any mutations
        let paragraphs = self.get_paragraphs();
        if paragraphs.is_empty() {
            return;
        }

        let current_para_idx = self.get_current_paragraph_index();
        let para = &paragraphs[current_para_idx];

        // Get cursor position
        let cursor = self.textarea.cursor();
        let cursor_row = cursor.0;
        let cursor_col = cursor.1;

        // Get all lines of this paragraph and clone them
        let lines = self.textarea.lines();
        let para_lines: Vec<String> = lines[para.start_line..=para.end_line]
            .iter()
            .map(|s| s.to_string())
            .collect();

        // Store paragraph boundaries
        let para_start = para.start_line;
        let para_end = para.end_line;

        // Calculate character offset within paragraph
        let mut char_offset = 0;
        for (idx, line) in para_lines.iter().enumerate() {
            let line_num = para_start + idx;
            if line_num < cursor_row {
                char_offset += line.len() + 1; // +1 for space joining lines
            } else if line_num == cursor_row {
                char_offset += cursor_col.min(line.len());
                break;
            }
        }

        // Join paragraph into single text
        let para_text = para_lines.join(" ");

        // Reflow the paragraph
        let reflowed_lines = reflow_text(&para_text, MAX_LINE_WIDTH);

        // Calculate new cursor position from character offset
        let mut remaining_offset = char_offset;
        let mut new_row = para_start;
        let mut new_col = 0;

        for (idx, line) in reflowed_lines.iter().enumerate() {
            let line_len = line.len();
            if remaining_offset <= line_len {
                new_row = para_start + idx;
                new_col = remaining_offset;
                break;
            }
            remaining_offset = remaining_offset.saturating_sub(line_len + 1); // +1 for the space
        }

        // Rebuild the entire document with the reflowed paragraph
        let all_lines = self.textarea.lines();
        let mut new_lines = Vec::new();

        // Lines before the paragraph
        for line in &all_lines[..para_start] {
            new_lines.push(line.clone());
        }

        // The reflowed paragraph
        new_lines.extend(reflowed_lines);

        // Lines after the paragraph
        if para_end + 1 < all_lines.len() {
            for line in &all_lines[para_end + 1..] {
                new_lines.push(line.clone());
            }
        }

        // Replace the entire textarea content
        self.textarea = TextArea::from(new_lines);

        // Move cursor to new position
        self.textarea.move_cursor(tui_textarea::CursorMove::Jump(
            new_row as u16,
            new_col as u16,
        ));
    }

    pub fn move_to_next_paragraph(&mut self) {
        let paragraphs = self.get_paragraphs();
        let current_para_idx = self.get_current_paragraph_index();

        if current_para_idx + 1 < paragraphs.len() {
            // Move to the start of the next paragraph
            let next_para = &paragraphs[current_para_idx + 1];
            self.textarea.move_cursor(tui_textarea::CursorMove::Jump(
                next_para.start_line as u16,
                0,
            ));
        } else if !paragraphs.is_empty() {
            // On the last paragraph - create a new paragraph
            let last_para = &paragraphs[current_para_idx];
            // Move to end of last line of current paragraph
            self.textarea.move_cursor(tui_textarea::CursorMove::Jump(
                last_para.end_line as u16,
                u16::MAX, // Move to end of line
            ));
            // Insert two newlines (blank line + new paragraph)
            self.textarea.insert_newline();
            self.textarea.insert_newline();
            self.mark_dirty();
        }
    }
}

#[derive(Debug, Clone)]
pub struct Paragraph<'a> {
    #[allow(dead_code)]
    pub lines: Vec<&'a str>,
    pub start_line: usize,
    pub end_line: usize,
}

/// Re-flow paragraphs to fit within the maximum line width
fn reflow_paragraphs(content: &str) -> Vec<String> {
    const MAX_LINE_WIDTH: usize = 55;

    let mut result = Vec::new();
    let mut current_paragraph = String::new();

    for line in content.lines() {
        let trimmed = line.trim();

        if trimmed.is_empty() {
            // End of paragraph - reflow and add to result
            if !current_paragraph.is_empty() {
                result.extend(reflow_text(&current_paragraph, MAX_LINE_WIDTH));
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
        result.extend(reflow_text(&current_paragraph, MAX_LINE_WIDTH));
    }

    result
}

/// Break text into lines at word boundaries, respecting max width
fn reflow_text(text: &str, max_width: usize) -> Vec<String> {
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
