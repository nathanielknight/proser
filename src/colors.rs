// Terminal color constants
// Uses the terminal's built-in color scheme instead of hard-coded RGB values
use ratatui::style::Color;

// Use Reset to let the terminal's default background show through
pub const BACKGROUND: Color = Color::Reset;

// Use terminal's default foreground (bright white in most themes)
pub const FOREGROUND: Color = Color::Reset;

// Use dark gray for dimmed/comment text
pub const COMMENT: Color = Color::DarkGray;

// Use terminal's cyan color
pub const CYAN: Color = Color::Cyan;

// Use terminal's red color
pub const RED: Color = Color::Red;

// Additional colors for future use
#[allow(dead_code)]
pub const SELECTION: Color = Color::DarkGray;
#[allow(dead_code)]
pub const GREEN: Color = Color::Green;
#[allow(dead_code)]
pub const ORANGE: Color = Color::Yellow;
#[allow(dead_code)]
pub const PINK: Color = Color::Magenta;
#[allow(dead_code)]
pub const PURPLE: Color = Color::Magenta;
#[allow(dead_code)]
pub const YELLOW: Color = Color::Yellow;
