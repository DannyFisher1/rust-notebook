use iced::widget::{button, column, container, row, scrollable, text, text_input};
use iced::{Alignment, Application, Command, Element, Length, Theme, Color, Background, Border};
use std::sync::{Arc, Mutex};

use crate::code_cell::CodeCell;
use crate::python_env::PythonEnvironment;

#[derive(Debug, Clone)]
pub enum Message {
    AddCell,
    RunCell(usize),
    RunAllCells,
    DeleteCell(usize),
    UpdateCellContent(usize, String),
    SaveNotebook,
    LoadNotebook,
    NotebookSaved(Result<(), String>),
    NotebookLoaded(Result<(), String>),
    CellExecuted(usize, Result<String, String>),
}

pub struct Notebook {
    python_env: Arc<Mutex<PythonEnvironment>>,
    cells: Vec<CodeCell>,
}

impl Application for Notebook {
    type Executor = iced::executor::Default;
    type Message = Message;
    type Theme = Theme;
    type Flags = ();

    fn new(_flags: ()) -> (Self, Command<Message>) {
        let mut python_env = PythonEnvironment::new();

        // Try to detect Python environment on startup
        if let Err(e) = python_env.detect_environment() {
            eprintln!("Failed to detect Python environment: {}", e);
        }

        (
            Self {
                python_env: Arc::new(Mutex::new(python_env)),
                cells: vec![CodeCell::new()],
            },
            Command::none(),
        )
    }

    fn title(&self) -> String {
        "Rust Notebook".to_string()
    }

    fn update(&mut self, message: Message) -> Command<Message> {
        match message {
            Message::AddCell => {
                self.cells.push(CodeCell::new());
                Command::none()
            }
            Message::RunCell(index) => {
                if let Some(cell) = self.cells.get_mut(index) {
                    cell.set_running(true);
                    let code = cell.get_code();
                    let python_env = self.python_env.clone();

                    Command::perform(
                        async move {
                            let mut env = python_env.lock().unwrap();
                            match env.execute_code(&code) {
                                Ok(output) => Ok(output.trim().to_string()),
                                Err(error) => Err(error.to_string()),
                            }
                        },
                        move |result| Message::CellExecuted(index, result),
                    )
                } else {
                    Command::none()
                }
            }
            Message::CellExecuted(index, result) => {
                if let Some(cell) = self.cells.get_mut(index) {
                    cell.set_running(false);
                    match result {
                        Ok(output) => {
                            cell.set_output(crate::output::CellOutput::new_text(output));
                        }
                        Err(error) => {
                            cell.set_output(crate::output::CellOutput::new_error(error));
                        }
                    }
                }
                Command::none()
            }
            Message::RunAllCells => {
                // For simplicity, run cells sequentially
                if let Some(cell) = self.cells.first_mut() {
                    cell.set_running(true);
                    let code = cell.get_code();
                    let python_env = self.python_env.clone();

                    Command::perform(
                        async move {
                            let mut env = python_env.lock().unwrap();
                            match env.execute_code(&code) {
                                Ok(output) => Ok(output.trim().to_string()),
                                Err(error) => Err(error.to_string()),
                            }
                        },
                        move |result| Message::CellExecuted(0, result),
                    )
                } else {
                    Command::none()
                }
            }
            Message::DeleteCell(index) => {
                if index < self.cells.len() {
                    self.cells.remove(index);
                }
                Command::none()
            }
            Message::UpdateCellContent(index, content) => {
                if let Some(cell) = self.cells.get_mut(index) {
                    cell.set_code(content);
                }
                Command::none()
            }
            Message::SaveNotebook => {
                // For now, just return success without actual file operations
                Command::perform(async { Ok(()) }, Message::NotebookSaved)
            }
            Message::LoadNotebook => {
                // For now, just return success without actual file operations
                Command::perform(async { Ok(()) }, Message::NotebookLoaded)
            }
            Message::NotebookSaved(_) | Message::NotebookLoaded(_) => {
                // Handle save/load results
                Command::none()
            }
        }
    }

    fn view(&self) -> Element<Message> {
        let header = self.view_header();
        let cells = self.view_cells();
        
        // Main container with padding
        let content = column![header, cells]
            .width(Length::Fill)
            .spacing(24)
            .padding(20);

        scrollable(content).into()
    }

    fn theme(&self) -> Theme {
        Theme::Light
    }
}

impl Notebook {
    fn view_header(&self) -> Element<Message> {
        let title = text("Notebook").size(28);

        let python_status = {
            let python_ready = self.python_env.lock().unwrap().is_ready();
            if python_ready {
                text("● Python").size(12)
            } else {
                text("● No Python").size(12)
            }
        };

        let add_cell_button = button(text("+ Code").size(13))
            .on_press(Message::AddCell);

        let run_all_button = button(text("Run All").size(13))
            .on_press(Message::RunAllCells);

        let header_row = row![
            title,
            iced::widget::Space::with_width(Length::Fill),
            python_status,
            iced::widget::Space::with_width(16),
            add_cell_button,
            iced::widget::Space::with_width(8),
            run_all_button
        ]
        .align_items(Alignment::Center);

        container(header_row)
            .width(Length::Fill)
            .padding([16, 24])
            .into()
    }

    fn view_cells(&self) -> Element<Message> {
        let cells: Vec<Element<Message>> = self
            .cells
            .iter()
            .enumerate()
            .map(|(index, cell)| self.view_cell(index, cell))
            .collect();

        container(
            column(cells)
                .spacing(16)
                .width(Length::FillPortion(8))
        )
        .width(Length::Fill)
        .center_x()
        .padding([0, 40])
        .into()
    }

    fn view_cell(&self, index: usize, cell: &CodeCell) -> Element<Message> {
        let cell_number = text(format!("[{}]", index + 1)).size(11);

        // Code input 
        let code_input = text_input("# Enter Python code here", &cell.get_code())
            .on_input(move |content| Message::UpdateCellContent(index, content))
            .font(iced::Font::MONOSPACE)
            .size(13)
            .padding(12);

        // Controls
        let run_button = button(text("Run").size(12))
            .on_press(Message::RunCell(index));

        let delete_button = button(text("×").size(16))
            .on_press(Message::DeleteCell(index));

        // Build cell layout
        let input_row = row![
            container(cell_number).width(40),
            iced::widget::Space::with_width(8),
            code_input,
            iced::widget::Space::with_width(8),
            run_button,
            delete_button
        ]
        .align_items(Alignment::Center);

        let mut cell_content = vec![input_row.into()];

        // Output display
        if let Some(output) = cell.get_output() {
            if !matches!(output, crate::output::CellOutput::Empty) {
                let output_text = match output {
                    crate::output::CellOutput::Text(content) => {
                        text(content)
                            .size(13)
                            .font(iced::Font::MONOSPACE)
                    }
                    crate::output::CellOutput::Error(error) => {
                        text(format!("Error: {}", error))
                            .size(13)
                            .font(iced::Font::MONOSPACE)
                    }
                    crate::output::CellOutput::Empty => {
                        text("")
                    }
                };

                let output_row = row![
                    iced::widget::Space::with_width(48),
                    container(output_text)
                        .padding([8, 12])
                        .width(Length::Fill)
                ];

                cell_content.push(iced::widget::Space::with_height(8).into());
                cell_content.push(output_row.into());
            }
        }

        // Show running state
        if cell.is_running() {
            let running_indicator = row![
                iced::widget::Space::with_width(48),
                text("Running...").size(11)
            ];
            cell_content.push(iced::widget::Space::with_height(4).into());
            cell_content.push(running_indicator.into());
        }

        container(column(cell_content))
            .width(Length::Fill)
            .padding([12, 0])
            .into()
    }
}

