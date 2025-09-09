use iced::{
    widget::{text_input},
    Element, Font,
};
use crate::syntax_highlighter::SyntaxHighlighter;

pub fn highlighted_text_input<'a, Message: Clone + 'static>(
    value: String,
    placeholder: &'a str,
    on_input: impl Fn(String) -> Message + 'static,
    _highlighter: &'a SyntaxHighlighter,
) -> Element<'a, Message> {
    // Simple text input for now
    text_input(placeholder, &value)
        .on_input(on_input)
        .font(Font::MONOSPACE)
        .padding([8, 12])
        .into()
}