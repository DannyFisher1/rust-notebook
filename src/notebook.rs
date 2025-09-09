use iced::widget::{button, column, container, row, scrollable, text, text_editor};
use iced::{Alignment, Application, Command, Element, Length, Theme, Event, Subscription};
use iced::keyboard::{Key, Modifiers};
use std::sync::{Arc, Mutex};

use crate::code_cell::CodeCell;
use crate::python_env::PythonEnvironment;
use crate::style::NotebookStyle;
use crate::syntax_highlighter::SyntaxHighlighter;
use crate::code_editor::code_editor;

#[derive(Debug, Clone)]
pub enum Message {
    AddCell,
    RunCell(usize),
    RunAllCells,
    DeleteCell(usize),
    EditCell(usize, text_editor::Action),
    SaveNotebook,
    LoadNotebook,
    NotebookSaved(Result<(), String>),
    NotebookLoaded(Result<(), String>),
    CellExecuted(usize, Result<String, String>),
    KeyPressed(Key, Modifiers),
    EventOccurred(Event),
}

pub struct Notebook {
    python_env: Arc<Mutex<PythonEnvironment>>,
    cells: Vec<CodeCell>,
    focused_cell: Option<usize>,
    syntax_highlighter: SyntaxHighlighter,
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
                focused_cell: Some(0),
                syntax_highlighter: SyntaxHighlighter::new(),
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
                self.focused_cell = Some(self.cells.len() - 1);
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
            Message::EditCell(index, action) => {
                if let Some(cell) = self.cells.get_mut(index) {
                    cell.get_content_mut().perform(action);
                    self.focused_cell = Some(index);
                }
                Command::none()
            }
            Message::KeyPressed(key, modifiers) => {
                match key {
                    Key::Named(iced::keyboard::key::Named::Enter) if modifiers.shift() => {
                        // Shift+Enter to run current cell
                        if let Some(focused_cell) = self.focused_cell {
                            self.update(Message::RunCell(focused_cell))
                        } else {
                            Command::none()
                        }
                    }
                    _ => Command::none(),
                }
            }
            Message::EventOccurred(event) => {
                match event {
                    Event::Keyboard(iced::keyboard::Event::KeyPressed { key, modifiers, .. }) => {
                        self.update(Message::KeyPressed(key, modifiers))
                    }
                    _ => Command::none(),
                }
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
        
        // Main container with minimal padding
        let content = column![header, cells]
            .width(Length::Fill)
            .spacing(0)
            .padding([8, 0]);

        scrollable(content).into()
    }

    fn theme(&self) -> Theme {
        crate::style::AppTheme::Dark.into()
    }

    fn subscription(&self) -> Subscription<Message> {
        iced::event::listen().map(Message::EventOccurred)
    }
}

impl Notebook {
    fn view_header(&self) -> Element<Message> {
        let python_status = {
            let python_ready = self.python_env.lock().unwrap().is_ready();
            if python_ready {
                text("●").size(10).style(NotebookStyle::SUCCESS)
            } else {
                text("●").size(10).style(NotebookStyle::ERROR)
            }
        };

        let add_cell_button = button(text("+").size(16))
            .on_press(Message::AddCell)
            .padding([4, 8]);

        let header_row = row![
            iced::widget::Space::with_width(Length::Fill),
            python_status,
            iced::widget::Space::with_width(12),
            add_cell_button,
        ]
        .align_items(Alignment::Center);

        container(header_row)
            .width(Length::Fill)
            .padding([4, 12])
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
                .spacing(1)
                .width(Length::Fill)
        )
        .width(Length::Fill)
        .padding([0, 0])
        .into()
    }

    fn view_cell<'a>(&'a self, index: usize, cell: &'a CodeCell) -> Element<'a, Message> {
        // Execution indicator
        let exec_indicator = if cell.is_running() {
            container(
                text("●").size(8).style(NotebookStyle::WARNING)
            )
            .width(24)
            .center_x()
        } else {
            container(
                text(format!("{}", index + 1)).size(10).style(NotebookStyle::TEXT_SECONDARY)
            )
            .width(24)
            .center_x()
        };

        // Code input with syntax highlighting
        let code_input = code_editor(
            cell.get_content(),
            move |action| Message::EditCell(index, action),
            &self.syntax_highlighter,
        );

        // Run button
        let run_button = button(text("▶").size(12))
            .on_press(Message::RunCell(index))
            .padding([4, 8]);

        // Input row with minimal styling
        let input_row = row![
            exec_indicator,
            container(code_input)
                .width(Length::Fill)
                .padding([4, 8]),
            run_button,
        ]
        .align_items(Alignment::Center)
        .padding([4, 8]);

        let mut cell_content = vec![input_row.into()];

        // Output display
        if let Some(output) = cell.get_output() {
            if !matches!(output, crate::output::CellOutput::Empty) {
                let (output_text, color) = match output {
                    crate::output::CellOutput::Text(content) => {
                        (content.clone(), NotebookStyle::TEXT)
                    }
                    crate::output::CellOutput::Error(error) => {
                        (error.clone(), NotebookStyle::ERROR)
                    }
                    crate::output::CellOutput::Empty => {
                        (String::new(), NotebookStyle::TEXT)
                    }
                };

                if !output_text.is_empty() {
                    let output_display = row![
                        iced::widget::Space::with_width(32),
                        text(output_text)
                            .size(13)
                            .font(iced::Font::MONOSPACE)
                            .style(color),
                    ]
                    .padding([4, 8, 8, 8]);

                    cell_content.push(output_display.into());
                }
            }
        }

        column(cell_content)
            .width(Length::Fill)
            .spacing(0)
            .into()
    }
}

