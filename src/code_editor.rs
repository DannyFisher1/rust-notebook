use crate::syntax_highlighter::SyntaxHighlighter;
use iced::advanced::text::highlighter;
use iced::{Element, widget::text_editor};

pub fn code_editor<'a, Message: Clone + 'static>(
    content: &'a text_editor::Content,
    on_action: impl Fn(text_editor::Action) -> Message + 'static,
    _highlighter: &'a SyntaxHighlighter,
) -> Element<'a, Message> {
    text_editor(content)
        .on_action(on_action)
        .highlight::<SyntaxHighlighter>(
            (), // settings
            |highlight, _theme| highlighter::Format {
                color: Some(*highlight),
                font: None,
            },
        )
        .into()
}
