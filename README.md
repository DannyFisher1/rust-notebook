# Rust Notebook

A sleek and minimal Jupyter notebook-like application built with Rust and egui. This application attaches to your existing Python virtual environment and provides a native, fast notebook experience without needing to start a Jupyter server.

## Features

### ✅ Core Functionality
- **Python Environment Integration**: Automatically detects and uses Python virtual environments in the current directory
- **Code Execution**: Execute Python code directly in your venv environment
- **Syntax Highlighting**: Beautiful syntax highlighting for Python code using syntect
- **Cell-based Interface**: Create and manage multiple code cells like traditional notebooks
- **Real-time Output**: See execution results, errors, and status indicators instantly

### ✅ User Interface
- **Dark Theme**: Modern dark theme with carefully chosen colors
- **Minimal Design**: Clean, distraction-free interface focused on productivity
- **Visual Feedback**: Running indicators, error highlighting, and status displays
- **Responsive Layout**: Proper spacing and visual hierarchy

### ✅ Persistence
- **Save/Load Notebooks**: Save your work as JSON files and load them later
- **File Dialogs**: Native file dialogs for opening and saving notebooks

## Building and Running

### Prerequisites
- Rust (latest stable version)
- Python 3.x (the application will detect your Python installation)

### Setup
1. Clone or navigate to the project directory
2. Create a Python virtual environment (optional but recommended):
   ```bash
   python3 -m venv venv
   ```
3. Build the application:
   ```bash
   cargo build --release
   ```
4. Run the application:
   ```bash
   cargo run --release
   ```

## Usage

### Basic Workflow
1. **Add Cells**: Click "➕ Add Cell" to create new code cells
2. **Write Code**: Type Python code in the cell editor
3. **Execute**: Click "▶️" to run individual cells or "▶️ Run All" to execute all cells
4. **View Results**: See output below each cell, with errors clearly marked

### Python Environment
The application automatically detects Python virtual environments in the current directory. It looks for:
- `venv/` directory
- `.venv/` directory
- `env/` directory
- `.env/` directory

If no venv is found, it falls back to system Python.

### Saving and Loading
- **Save**: Click "💾 Save" to save your notebook as a JSON file
- **Load**: Click "📁 Load" to open a previously saved notebook

## Architecture

### Core Components
- **`main.rs`**: Application entry point and UI styling setup
- **`notebook.rs`**: Main notebook interface and cell management
- **`code_cell.rs`**: Individual code cell implementation with syntax highlighting
- **`python_env.rs`**: Python environment detection and code execution
- **`output.rs`**: Output handling and display formatting

### Dependencies
- **eframe/egui**: Modern immediate mode GUI framework
- **syntect**: Syntax highlighting engine
- **serde**: Serialization for notebook persistence
- **tokio**: Async runtime (for future enhancements)
- **rfd**: Native file dialogs
- **directories**: Cross-platform directory handling

## Key Features in Detail

### Python Integration
Unlike traditional Jupyter notebooks that start their own Python process, this application attaches to your existing Python environment. This means:
- Uses your existing packages and dependencies
- Respects your virtual environment setup
- No additional Python processes to manage

### Syntax Highlighting
Powered by syntect, the application provides:
- Accurate Python syntax highlighting
- Dark theme optimized for readability
- Fast rendering with minimal performance impact

### Output Display
Smart output handling that:
- Shows only non-empty results
- Clearly distinguishes between successful output and errors
- Provides visual running indicators during execution

### UI Polish
The interface features:
- Consistent dark theme throughout
- Rounded corners and subtle shadows
- Color-coded buttons for different actions
- Proper spacing and visual hierarchy
- Responsive design that scales with window size

## Future Enhancements

The codebase is structured to easily support future enhancements such as:
- Image and plot display in outputs
- DataFrame visualization
- Markdown cell support
- Keyboard shortcuts
- Multiple kernel support
- Plugin system for extensions

## Development

### Building for Development
```bash
cargo build
```

### Running Tests
```bash
cargo test
```

### Code Organization
The project follows Rust best practices with:
- Clear module separation
- Proper error handling with `anyhow`
- Efficient memory usage
- Cross-platform compatibility

## License

This project is open source and available under the MIT License.

---

Built with ❤️ using Rust, egui, and Python integration.
# rust-notebook
