mod app;
mod colors;
mod ui;

use app::App;
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEvent, KeyModifiers},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};
use std::{
    env,
    io::{self, Stdout},
    path::PathBuf,
    time::Duration,
};
use tui_textarea::{Input, Key};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();

    if args.len() != 2 {
        eprintln!("Usage: {} <filename>", env!("CARGO_PKG_NAME"));
        std::process::exit(1);
    }

    let file_path = PathBuf::from(&args[1]);

    // Initialize app
    let mut app = App::new(file_path)?;

    // Setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // Run app
    let res = run_app(&mut terminal, &mut app);

    // Restore terminal
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    if let Err(err) = res {
        eprintln!("Error: {}", err);
        std::process::exit(1);
    }

    Ok(())
}

fn run_app(terminal: &mut Terminal<CrosstermBackend<Stdout>>, app: &mut App) -> Result<()> {
    loop {
        // Adjust scroll to keep cursor visible
        let viewport_height = terminal.size()?.height.saturating_sub(2) as usize; // Subtract top and bottom status bars
        app.adjust_scroll(viewport_height);

        terminal.draw(|f| ui::draw(f, app))?;

        // Update save indicator
        app.update_save_indicator();

        // Check for autosave
        if app.should_autosave() {
            app.save()?;
        }

        // Handle events with timeout for autosave
        if event::poll(Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                handle_key_event(app, key)?;
            }
        }

        if app.should_quit {
            break;
        }
    }

    Ok(())
}

fn handle_key_event(app: &mut App, key: KeyEvent) -> Result<()> {
    // If quit warning is showing, handle specially
    if app.quit_warning {
        match (key.code, key.modifiers) {
            (KeyCode::Char('q'), KeyModifiers::CONTROL) => {
                app.confirm_quit();
            }
            (KeyCode::Char('s'), KeyModifiers::CONTROL) => {
                app.save()?;
                app.cancel_quit();
            }
            _ => {
                app.cancel_quit();
            }
        }
        return Ok(());
    }

    // Application-level commands
    match (key.code, key.modifiers) {
        (KeyCode::Char('q'), KeyModifiers::CONTROL) => {
            app.request_quit();
            return Ok(());
        }
        (KeyCode::Char('s'), KeyModifiers::CONTROL) => {
            app.save()?;
            return Ok(());
        }
        (KeyCode::Char('k'), KeyModifiers::CONTROL) => {
            // Delete from cursor to end of line
            let content_before = app.textarea.lines().join("\n");
            app.textarea.delete_line_by_end();
            let content_after = app.textarea.lines().join("\n");
            if content_before != content_after {
                app.mark_dirty();
            }
            return Ok(());
        }
        (KeyCode::Char('z'), KeyModifiers::CONTROL) => {
            // Undo
            if app.textarea.undo() {
                app.mark_dirty();
            }
            return Ok(());
        }
        (KeyCode::Char('y'), KeyModifiers::CONTROL) => {
            // Redo
            if app.textarea.redo() {
                app.mark_dirty();
            }
            return Ok(());
        }
        _ => {}
    }

    // Handle PageUp/PageDown to navigate by paragraph
    match key.code {
        KeyCode::PageUp => {
            app.move_to_previous_paragraph();
            return Ok(());
        }
        KeyCode::PageDown => {
            app.move_to_next_paragraph();
            return Ok(());
        }
        _ => {}
    }

    // Convert to tui-textarea Input and handle text editing
    let input = key_event_to_input(key);

    // Track if content changed
    let content_before = app.textarea.lines().join("\n");

    app.textarea.input(input);

    // Reflow current paragraph if any line is too long
    reflow_if_needed(app);

    let content_after = app.textarea.lines().join("\n");
    if content_before != content_after {
        app.mark_dirty();
    }

    Ok(())
}

/// Reflow the current paragraph if any line exceeds the text width
fn reflow_if_needed(app: &mut App) {
    const MAX_LINE_WIDTH: usize = 55;

    // Check if any line in the current paragraph exceeds max width
    let paragraphs = app.get_paragraphs();
    if paragraphs.is_empty() {
        return;
    }

    let current_para_idx = app.get_current_paragraph_index();
    let para = &paragraphs[current_para_idx];

    let lines = app.textarea.lines();
    let mut needs_reflow = false;

    for line_idx in para.start_line..=para.end_line {
        if line_idx < lines.len() && lines[line_idx].len() > MAX_LINE_WIDTH {
            needs_reflow = true;
            break;
        }
    }

    if needs_reflow {
        app.reflow_current_paragraph();
    }
}

fn key_event_to_input(key: KeyEvent) -> Input {
    let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
    let alt = key.modifiers.contains(KeyModifiers::ALT);
    let shift = key.modifiers.contains(KeyModifiers::SHIFT);

    // Map special Emacs/macOS bindings
    match (key.code, ctrl, alt, shift) {
        // Ctrl bindings
        (KeyCode::Char('a'), true, false, _) => Input { key: Key::Home, ctrl: false, alt: false, shift },
        (KeyCode::Char('e'), true, false, _) => Input { key: Key::End, ctrl: false, alt: false, shift },
        (KeyCode::Char('f'), true, false, _) => Input { key: Key::Right, ctrl: false, alt: false, shift },
        (KeyCode::Char('b'), true, false, _) => Input { key: Key::Left, ctrl: false, alt: false, shift },
        (KeyCode::Char('n'), true, false, _) => Input { key: Key::Down, ctrl: false, alt: false, shift },
        (KeyCode::Char('p'), true, false, _) => Input { key: Key::Up, ctrl: false, alt: false, shift },
        (KeyCode::Char('d'), true, false, _) => Input { key: Key::Delete, ctrl: false, alt: false, shift },
        (KeyCode::Char('h'), true, false, _) => Input { key: Key::Backspace, ctrl: false, alt: false, shift },

        // Alt bindings
        (KeyCode::Char('f'), false, true, _) => Input { key: Key::Right, ctrl: true, alt: false, shift },
        (KeyCode::Char('b'), false, true, _) => Input { key: Key::Left, ctrl: true, alt: false, shift },
        (KeyCode::Char('d'), false, true, _) => Input { key: Key::Delete, ctrl: true, alt: false, shift: false },

        // Arrow keys
        (KeyCode::Up, _, _, _) => Input { key: Key::Up, ctrl, alt, shift },
        (KeyCode::Down, _, _, _) => Input { key: Key::Down, ctrl, alt, shift },
        (KeyCode::Left, _, _, _) => Input { key: Key::Left, ctrl, alt, shift },
        (KeyCode::Right, _, _, _) => Input { key: Key::Right, ctrl, alt, shift },

        // Other special keys
        (KeyCode::Home, _, _, _) => Input { key: Key::Home, ctrl, alt, shift },
        (KeyCode::End, _, _, _) => Input { key: Key::End, ctrl, alt, shift },
        // PageUp/PageDown are handled separately in handle_key_event
        (KeyCode::Backspace, _, _, _) => Input { key: Key::Backspace, ctrl, alt, shift },
        (KeyCode::Delete, _, _, _) => Input { key: Key::Delete, ctrl, alt, shift },
        (KeyCode::Enter, _, _, _) => Input { key: Key::Enter, ctrl, alt, shift },
        (KeyCode::Tab, _, _, _) => Input { key: Key::Tab, ctrl, alt, shift },
        (KeyCode::Esc, _, _, _) => Input { key: Key::Esc, ctrl, alt, shift },

        // Regular characters
        (KeyCode::Char(c), _, _, _) => Input {
            key: Key::Char(c),
            ctrl,
            alt,
            shift,
        },

        // Fallback
        _ => Input {
            key: Key::Null,
            ctrl: false,
            alt: false,
            shift: false,
        },
    }
}
