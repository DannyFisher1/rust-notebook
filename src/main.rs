use iced::{Application, Settings, Size, Pixels};

mod notebook;
mod python_env;
mod code_cell;
mod output;
mod style;
mod syntax_highlighter;
mod highlighted_text_input;
mod code_editor;

use notebook::Notebook;

fn main() -> iced::Result {
    Notebook::run(Settings {
        window: iced::window::Settings {
            size: Size::new(1200.0, 800.0),
            position: iced::window::Position::Centered,
            min_size: Some(Size::new(800.0, 600.0)),
            max_size: None,
            visible: true,
            resizable: true,
            decorations: true,
            transparent: false,
            level: iced::window::Level::Normal,
            icon: None,
            platform_specific: Default::default(),
            exit_on_close_request: true,
        },
        default_font: Default::default(),
        default_text_size: Pixels(14.0),
        antialiasing: true,
        ..Default::default()
    })
}
