use crate::app::App;
use crate::colors;
use ratatui::{
    layout::{Alignment, Constraint, Layout, Rect},
    style::Style,
    text::{Line, Span},
    widgets::Paragraph,
    Frame,
};

const TEXT_WIDTH: u16 = 55;

pub fn draw(f: &mut Frame, app: &App) {
    let size = f.area();

    // Create main layout with border
    let chunks = Layout::default()
        .constraints([Constraint::Length(1), Constraint::Min(0), Constraint::Length(1)])
        .split(size);

    // Top status bar
    draw_top_status(f, app, chunks[0]);

    // Main text area
    draw_text_area(f, app, chunks[1]);

    // Bottom status bar
    draw_bottom_status(f, app, chunks[2]);
}

fn draw_top_status(f: &mut Frame, app: &App, area: Rect) {
    let filename = app
        .file_path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("untitled");

    let left = Span::styled(
        format!(" {}", filename),
        Style::default().fg(colors::CYAN),
    );

    let right = if app.quit_warning {
        Span::styled(
            " Unsaved changes! Ctrl+Q to quit, Ctrl+S to save ",
            Style::default().fg(colors::RED),
        )
    } else {
        let modified_indicator = if app.dirty { " [modified]" } else { "" };
        let save_indicator = if app.show_save_indicator {
            " [saved]"
        } else {
            ""
        };
        Span::styled(
            format!("{}{} ", modified_indicator, save_indicator),
            Style::default().fg(colors::COMMENT),
        )
    };

    let right_text_len = right.content.len();

    let line = Line::from(vec![
        left,
        Span::raw(" ".repeat(
            area.width
                .saturating_sub(filename.len() as u16 + 2)
                .saturating_sub(right_text_len as u16)
                as usize,
        )),
        right,
    ]);

    let paragraph = Paragraph::new(line).style(Style::default().bg(colors::BACKGROUND));
    f.render_widget(paragraph, area);
}

fn draw_bottom_status(f: &mut Frame, app: &App, area: Rect) {
    let word_count = format!(" {} words ", app.word_count());

    let line = Line::from(vec![Span::styled(
        word_count,
        Style::default().fg(colors::COMMENT),
    )]);

    let paragraph = Paragraph::new(line)
        .alignment(Alignment::Center)
        .style(Style::default().bg(colors::BACKGROUND));
    f.render_widget(paragraph, area);
}

fn draw_text_area(f: &mut Frame, app: &App, area: Rect) {
    // Calculate centered area
    let text_area = center_rect(TEXT_WIDTH, area);

    // Get current paragraph info for styling
    let current_para_idx = app.get_current_paragraph_index();
    let paragraphs = app.get_paragraphs();

    // Render using a custom approach that dims non-current paragraphs
    // We'll render the textarea content line by line with appropriate styling
    let lines = app.textarea.lines();
    let mut y = 0;

    // Start rendering from the scroll offset
    for (line_idx, line) in lines.iter().enumerate().skip(app.scroll_offset) {
        if y >= text_area.height {
            break;
        }

        // Determine if this line is in the current paragraph
        let mut in_current_para = false;
        if let Some(para) = paragraphs.get(current_para_idx) {
            if line_idx >= para.start_line && line_idx <= para.end_line {
                in_current_para = true;
            }
        }

        let style = if in_current_para {
            Style::default().fg(colors::FOREGROUND).bg(colors::BACKGROUND)
        } else {
            Style::default().fg(colors::COMMENT).bg(colors::BACKGROUND)
        };

        // Render the line
        let line_widget = Paragraph::new(line.as_str())
            .style(style);

        let line_rect = Rect {
            x: text_area.x,
            y: text_area.y + y,
            width: text_area.width,
            height: 1,
        };

        f.render_widget(line_widget, line_rect);
        y += 1;
    }

    // Set cursor position - tui-textarea cursor is (row, col)
    // Adjust for scroll offset
    let cursor = app.textarea.cursor();
    let cursor_row_in_viewport = cursor.0.saturating_sub(app.scroll_offset);

    if cursor_row_in_viewport < text_area.height as usize {
        f.set_cursor_position((
            text_area.x + cursor.1.min(text_area.width as usize - 1) as u16,
            text_area.y + cursor_row_in_viewport as u16,
        ));
    }
}

fn center_rect(width: u16, area: Rect) -> Rect {
    let margin_x = area.width.saturating_sub(width) / 2;

    Rect {
        x: area.x + margin_x,
        y: area.y,
        width: width.min(area.width),
        height: area.height,
    }
}
