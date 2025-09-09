use iced::{Background, Color, Theme};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppTheme {
    Dark,
    Light,
}

impl Default for AppTheme {
    fn default() -> Self {
        AppTheme::Dark
    }
}

impl From<AppTheme> for Theme {
    fn from(theme: AppTheme) -> Self {
        match theme {
            AppTheme::Dark => Theme::custom_with_fn("Dark", |_theme| iced::theme::Palette {
                background: Color::from_rgb(0.08, 0.09, 0.11), // Very dark blue-gray
                text: Color::from_rgb(0.95, 0.96, 0.98),       // Almost white
                primary: Color::from_rgb(0.25, 0.65, 0.85),    // Bright blue
                success: Color::from_rgb(0.22, 0.75, 0.52),    // Green
                danger: Color::from_rgb(0.89, 0.36, 0.40),     // Red
            }),
            AppTheme::Light => Theme::Light,
        }
    }
}

pub struct NotebookStyle;

impl NotebookStyle {
    // Modern color palette inspired by Jupyter
    pub const BACKGROUND: Color = Color::from_rgb(0.08, 0.09, 0.11);
    pub const SURFACE: Color = Color::from_rgb(0.12, 0.14, 0.16);
    pub const SURFACE_HOVER: Color = Color::from_rgb(0.15, 0.17, 0.19);
    pub const ACCENT: Color = Color::from_rgb(0.25, 0.65, 0.85);
    pub const SUCCESS: Color = Color::from_rgb(0.22, 0.75, 0.52);
    pub const ERROR: Color = Color::from_rgb(0.89, 0.36, 0.40);
    pub const WARNING: Color = Color::from_rgb(0.95, 0.77, 0.30);
    pub const TEXT: Color = Color::from_rgb(0.95, 0.96, 0.98);
    pub const TEXT_SECONDARY: Color = Color::from_rgb(0.65, 0.67, 0.69);
    pub const BORDER: Color = Color::from_rgb(0.25, 0.27, 0.29);

    pub fn background() -> Background {
        Background::Color(Self::BACKGROUND)
    }

    pub fn surface() -> Background {
        Background::Color(Self::SURFACE)
    }

    pub fn accent() -> Background {
        Background::Color(Self::ACCENT)
    }

    pub fn success() -> Background {
        Background::Color(Self::SUCCESS)
    }

    pub fn error() -> Background {
        Background::Color(Self::ERROR)
    }
}
