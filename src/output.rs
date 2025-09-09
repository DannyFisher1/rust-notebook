#[derive(Clone)]
pub enum CellOutput {
    Text(String),
    Error(String),
    Empty,
    // Future: Image(Vec<u8>), DataFrame(String), Plot(String), etc.
}

impl CellOutput {
    pub fn new_text(text: String) -> Self {
        if text.trim().is_empty() {
            CellOutput::Empty
        } else {
            CellOutput::Text(text)
        }
    }

    pub fn new_error(error: String) -> Self {
        CellOutput::Error(error.trim().to_string())
    }

    pub fn is_empty(&self) -> bool {
        matches!(self, CellOutput::Empty)
    }

    pub fn get_text(&self) -> Option<&str> {
        match self {
            CellOutput::Text(text) => Some(text),
            CellOutput::Error(error) => Some(error),
            CellOutput::Empty => None,
        }
    }
}
