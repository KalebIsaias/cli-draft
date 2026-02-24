use console::Color;

/// Palette for the UI
pub struct Theme {
    pub primary: Color,
    pub secondary: Color,
    pub error: Color,
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            primary: Color::Cyan,
            secondary: Color::Magenta,
            error: Color::Red,
        }
    }
}
