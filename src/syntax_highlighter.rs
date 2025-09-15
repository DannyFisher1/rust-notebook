// FIX: Removed unused `text_editor` import
use iced::advanced::text::Highlighter;
use iced::{
    Color, Element, Font,
    widget::{column, row, text},
};
use syntect::easy::HighlightLines;
use syntect::highlighting::{Style as SyntectStyle, ThemeSet};
use syntect::parsing::SyntaxSet;
use syntect::util::LinesWithEndings;

pub struct SyntaxHighlighter {
    syntax_set: SyntaxSet,
    theme_set: ThemeSet,
    current_line: usize,
}

impl SyntaxHighlighter {
    pub fn new() -> Self {
        Self {
            syntax_set: SyntaxSet::load_defaults_newlines(),
            theme_set: ThemeSet::load_defaults(),
            current_line: 0,
        }
    }

    pub fn highlight_python<'a, Message: 'a>(&self, code: &str) -> Element<'a, Message> {
        let python_syntax = self
            .syntax_set
            .find_syntax_by_extension("py")
            .unwrap_or_else(|| self.syntax_set.find_syntax_plain_text());

        let theme = &self.theme_set.themes["base16-ocean.dark"];
        let mut highlighter = HighlightLines::new(python_syntax, theme);

        let mut lines = Vec::new();

        for line in LinesWithEndings::from(code) {
            if let Ok(ranges) = highlighter.highlight_line(line, &self.syntax_set) {
                let mut line_elements = Vec::new();
                for (style, text_part) in ranges {
                    let color = syntect_to_iced_color(&style);
                    line_elements.push(
                        text(text_part)
                            .font(Font::MONOSPACE)
                            .size(14)
                            .style(color)
                            .into(),
                    );
                }
                if !line_elements.is_empty() {
                    lines.push(row(line_elements).into());
                }
            } else {
                // Fallback to plain text
                lines.push(
                    text(line)
                        .font(Font::MONOSPACE)
                        .size(14)
                        .style(Color::from_rgb(0.9, 0.9, 0.9))
                        .into(),
                );
            }
        }

        if lines.is_empty() {
            text("")
                .font(Font::MONOSPACE)
                .style(Color::from_rgb(0.9, 0.9, 0.9))
                .into()
        } else {
            column(lines).spacing(0).into()
        }
    }
}

fn syntect_to_iced_color(style: &SyntectStyle) -> Color {
    Color::from_rgba8(
        style.foreground.r,
        style.foreground.g,
        style.foreground.b,
        style.foreground.a as f32 / 255.0,
    )
}

impl Highlighter for SyntaxHighlighter {
    type Settings = ();
    type Highlight = Color;
    type Iterator<'a> = std::vec::IntoIter<(std::ops::Range<usize>, Self::Highlight)>;

    fn new(_settings: &Self::Settings) -> Self {
        Self {
            syntax_set: SyntaxSet::load_defaults_newlines(),
            theme_set: ThemeSet::load_defaults(),
            current_line: 0,
        }
    }

    fn update(&mut self, _new_settings: &Self::Settings) {
        // Nothing to update for now
    }

    fn change_line(&mut self, line: usize) {
        self.current_line = line;
    }

    fn highlight_line(&mut self, line: &str) -> Self::Iterator<'_> {
        let python_syntax = self
            .syntax_set
            .find_syntax_by_extension("py")
            .unwrap_or_else(|| self.syntax_set.find_syntax_plain_text());

        let theme = &self.theme_set.themes["base16-ocean.dark"];
        let mut highlighter = HighlightLines::new(python_syntax, theme);

        let mut highlights = Vec::new();
        let mut char_offset = 0;

        if let Ok(ranges) = highlighter.highlight_line(line, &self.syntax_set) {
            for (style, text_part) in ranges {
                let color = syntect_to_iced_color(&style);
                let start = char_offset;
                let end = char_offset + text_part.len();
                highlights.push((start..end, color));
                char_offset = end;
            }
        }

        highlights.into_iter()
    }

    fn current_line(&self) -> usize {
        self.current_line
    }
}
