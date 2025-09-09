use crate::output::CellOutput;

#[derive(Clone)]
pub struct CodeCell {
    code: String,
    output: Option<CellOutput>,
    is_running: bool,
}

impl CodeCell {
    pub fn new() -> Self {
        Self {
            code: String::new(),
            output: None,
            is_running: false,
        }
    }

    pub fn get_code(&self) -> String {
        self.code.clone()
    }

    pub fn set_code(&mut self, code: String) {
        self.code = code;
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
}
