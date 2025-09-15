use crate::code_cell::CodeCell;
use crate::code_editor::code_editor;
use crate::python_env::PythonEnvironment;
use crate::style::NotebookStyle;
use crate::syntax_highlighter::SyntaxHighlighter;
use iced::keyboard::{self, Modifiers};
use iced::widget::{button, column, container, mouse_area, row, scrollable, text, text_editor};
use iced::{Alignment, Application, Command, Element, Event, Length, Subscription, Theme};
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone)]
pub enum Message {
    AddCell,
    RunCell(usize),
    RunAllCells,
    DeleteCell(usize),
    CellAction(usize, text_editor::Action),
    SaveNotebook,
    LoadNotebook,
    NotebookSaved(Result<(), String>),
    NotebookLoaded(Result<(), String>),
    CellExecuted(usize, Result<String, String>),
    FocusCell(usize),
    EventOccurred(Event),
}

pub struct Notebook {
    python_env: Arc<Mutex<PythonEnvironment>>,
    cells: Vec<CodeCell>,
    focused_cell: Option<usize>,
    syntax_highlighter: SyntaxHighlighter,
    execution_counter: usize,
    current_modifiers: Modifiers,
}

impl Application for Notebook {
    type Executor = iced::executor::Default;
    type Message = Message;
    type Theme = Theme;
    type Flags = ();

    fn new(_flags: ()) -> (Self, Command<Message>) {
        let mut python_env = PythonEnvironment::new();
        if let Err(e) = python_env.detect_environment() {
            eprintln!("Failed to detect Python environment: {}", e);
        }
        (
            Self {
                python_env: Arc::new(Mutex::new(python_env)),
                cells: vec![CodeCell::new()],
                focused_cell: Some(0),
                syntax_highlighter: SyntaxHighlighter::new(),
                execution_counter: 0,
                current_modifiers: Modifiers::empty(),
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
                    self.execution_counter += 1;
                    cell.set_execution_count(self.execution_counter);
                    let code = cell.get_code();
                    let python_env = self.python_env.clone();
                    return Command::perform(
                        async move {
                            let mut env = python_env.lock().unwrap();
                            match env.execute_code(&code) {
                                Ok(output) => Ok(output.trim().to_string()),
                                Err(error) => Err(error.to_string()),
                            }
                        },
                        move |result| Message::CellExecuted(index, result),
                    );
                }
                Command::none()
            }
            Message::CellExecuted(index, result) => {
                if let Some(cell) = self.cells.get_mut(index) {
                    cell.set_running(false);
                    let was_successful = result.is_ok();
                    match result {
                        Ok(output) => cell.set_output(crate::output::CellOutput::new_text(output)),
                        Err(error) => cell.set_output(crate::output::CellOutput::new_error(error)),
                    }
                    if was_successful && index == self.cells.len() - 1 {
                        self.cells.push(CodeCell::new());
                        self.focused_cell = Some(self.cells.len() - 1);
                    }
                }
                Command::none()
            }
            Message::RunAllCells => {
                if !self.cells.is_empty() {
                    return self.update(Message::RunCell(0));
                }
                Command::none()
            }
            Message::DeleteCell(index) => {
                if index < self.cells.len() {
                    self.cells.remove(index);
                    if self.focused_cell == Some(index) {
                        self.focused_cell = if index > 0 {
                            Some(index - 1)
                        } else if !self.cells.is_empty() {
                            Some(0)
                        } else {
                            None
                        };
                    }
                }
                Command::none()
            }
            Message::CellAction(index, action) => {
                self.focused_cell = Some(index);
                // --- THIS IS THE CORRECTED LOGIC ---
                // We match the specific `Enter` action from the text editor.
                if let text_editor::Action::Edit(text_editor::Edit::Enter) = action {
                    let is_run_shortcut = self.current_modifiers.control()
                        || self.current_modifiers.command()
                        || self.current_modifiers.logo();

                    if is_run_shortcut {
                        // Intercept the action and run the cell instead of inserting a newline.
                        return self.update(Message::RunCell(index));
                    }
                }

                // For any other action, perform it normally.
                if let Some(cell) = self.cells.get_mut(index) {
                    cell.get_content_mut().perform(action);
                }
                Command::none()
            }
            Message::FocusCell(index) => {
                self.focused_cell = Some(index);
                Command::none()
            }
            Message::EventOccurred(event) => {
                // This handler's only job is to keep our modifier state current.
                if let Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers)) = event {
                    self.current_modifiers = modifiers;
                }
                Command::none()
            }
            _ => Command::none(),
        }
    }

    fn view(&self) -> Element<Message> {
        let header = self.view_header();
        let cells = self.view_cells();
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
            let color = if python_ready {
                NotebookStyle::SUCCESS
            } else {
                NotebookStyle::ERROR
            };
            text("●").size(10).style(color)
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
        let cells = self
            .cells
            .iter()
            .enumerate()
            .map(|(i, cell)| self.view_cell(i, cell));
        column(cells).spacing(1).width(Length::Fill).into()
    }

    fn view_cell<'a>(&'a self, index: usize, cell: &'a CodeCell) -> Element<'a, Message> {
        let exec_indicator = if cell.is_running() {
            container(text("*").size(14).style(NotebookStyle::WARNING))
        } else {
            let display_text = cell
                .get_execution_count()
                .map_or_else(|| "[ ]".to_string(), |c| format!("[{}]", c));
            container(
                button(
                    text(display_text)
                        .size(14)
                        .style(NotebookStyle::TEXT_SECONDARY),
                )
                .on_press(Message::RunCell(index))
                .padding([4, 6]),
            )
        }
        .width(48)
        .center_x();

        let code_input = code_editor(
            cell.get_content(),
            move |action| Message::CellAction(index, action),
            &self.syntax_highlighter,
        );

        let editor_area = mouse_area(container(code_input).width(Length::Fill).padding([4, 8]))
            .on_press(Message::FocusCell(index));

        let input_row = row![exec_indicator, editor_area]
            .align_items(Alignment::Center)
            .padding([4, 8]);

        let mut cell_content = vec![input_row.into()];
        if let Some(output) = cell.get_output() {
            if !output.is_empty() {
                let (output_text, color) = match output {
                    crate::output::CellOutput::Text(t) => (t.clone(), NotebookStyle::TEXT),
                    crate::output::CellOutput::Error(e) => (e.clone(), NotebookStyle::ERROR),
                    _ => (String::new(), NotebookStyle::TEXT),
                };
                if !output_text.is_empty() {
                    let output_display = row![
                        iced::widget::Space::with_width(48),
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
        column(cell_content).width(Length::Fill).spacing(0).into()
    }
}
