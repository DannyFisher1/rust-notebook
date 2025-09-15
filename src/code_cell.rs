use crate::output::CellOutput;
use iced::widget::text_editor;

pub struct CodeCell {
    content: text_editor::Content,
    output: Option<CellOutput>,
    is_running: bool,
    execution_count: Option<usize>,
}

impl CodeCell {
    pub fn new() -> Self {
        Self {
            content: text_editor::Content::new(),
            output: None,
            is_running: false,
            execution_count: None,
        }
    }

    pub fn get_code(&self) -> String {
        self.content.text()
    }

    pub fn get_content(&self) -> &text_editor::Content {
        &self.content
    }

    pub fn get_content_mut(&mut self) -> &mut text_editor::Content {
        &mut self.content
    }

    pub fn set_code(&mut self, text: String) {
        self.content = text_editor::Content::with_text(&text);
    }

    

    pub fn set_output(&mut self, output: CellOutput) {
        self.output = Some(output);
    }

    pub fn clear_output(&mut self) {
        self.output = None;
    }

    pub fn set_running(&mut self, running: bool) {
        self.is_running = running;
    }

    pub fn is_running(&self) -> bool {
        self.is_running
    }

    pub fn get_output(&self) -> Option<&CellOutput> {
        self.output.as_ref()
    }

    pub fn set_execution_count(&mut self, count: usize) {
        self.execution_count = Some(count);
    }

    pub fn get_execution_count(&self) -> Option<usize> {
        self.execution_count
    }
}
