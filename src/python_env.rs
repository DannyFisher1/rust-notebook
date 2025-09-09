use std::path::PathBuf;
use std::process::{Command, Stdio, Child};
use std::io::{Read, Write, BufReader, BufRead};
use anyhow::{Result, Context};
use std::sync::{Arc, Mutex};

pub struct PythonEnvironment {
    python_executable: Option<PathBuf>,
    venv_path: Option<PathBuf>,
    interpreter: Option<Arc<Mutex<Child>>>,
}

impl PythonEnvironment {
    pub fn new() -> Self {
        Self {
            python_executable: None,
            venv_path: None,
            interpreter: None,
        }
    }

    pub fn detect_environment(&mut self) -> Result<()> {
        // First, try to find a virtual environment in the current directory
        let current_dir = std::env::current_dir()?;

        // Common venv directory names
        let venv_names = ["venv", ".venv", "env", ".env"];

        for venv_name in &venv_names {
            let venv_path = current_dir.join(venv_name);
            if venv_path.exists() && venv_path.is_dir() {
                // Check for Python executable in venv
                #[cfg(target_os = "windows")]
                let python_exe = venv_path.join("Scripts").join("python.exe");
                #[cfg(not(target_os = "windows"))]
                let python_exe = venv_path.join("bin").join("python");

                if python_exe.exists() {
                    self.python_executable = Some(python_exe);
                    self.venv_path = Some(venv_path);
                    return Ok(());
                }
            }
        }

        // If no venv found, try system Python
        self.find_system_python()
    }

    fn find_system_python(&mut self) -> Result<()> {
        // Try common Python executable names
        let python_commands = ["python3", "python", "py"];

        for cmd in &python_commands {
            if let Ok(output) = Command::new(cmd)
                .arg("--version")
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
            {
                if output.success() {
                    self.python_executable = Some(PathBuf::from(cmd));
                    return Ok(());
                }
            }
        }

        Err(anyhow::anyhow!("No Python executable found"))
    }

    pub fn start_interpreter(&mut self) -> Result<()> {
        let python_cmd = self.python_executable
            .as_ref()
            .context("No Python executable configured")?;

        // Start Python with unbuffered output and in interactive mode
        let child = Command::new(python_cmd)
            .arg("-u")  // Unbuffered output
            .arg("-i")  // Interactive mode
            .arg("-c")
            .arg(r#"
import sys
import io
import contextlib
import json

# Set up for better output
sys.ps1 = ''
sys.ps2 = ''

def execute_cell(code):
    # Capture stdout
    stdout_capture = io.StringIO()
    result = None
    error = None
    
    try:
        # Split code into lines for proper execution
        lines = code.strip().split('\n')
        
        # Execute all but the last line normally
        if len(lines) > 1:
            exec('\n'.join(lines[:-1]), globals())
        
        # Evaluate the last line to get its value
        if lines:
            last_line = lines[-1].strip()
            if last_line:
                with contextlib.redirect_stdout(stdout_capture):
                    # Try to evaluate as expression first
                    try:
                        result = eval(last_line, globals())
                    except SyntaxError:
                        # If not an expression, execute as statement
                        exec(last_line, globals())
                        result = None
    except Exception as e:
        error = str(e)
    
    # Get captured output
    output = stdout_capture.getvalue()
    
    # Format result
    if error:
        return json.dumps({'error': error})
    elif result is not None:
        # Auto-display the result (like IPython)
        return json.dumps({'output': output, 'result': repr(result)})
    elif output:
        return json.dumps({'output': output})
    else:
        return json.dumps({'output': ''})

print("PYTHON_READY")
sys.stdout.flush()
"#)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .context("Failed to spawn Python interpreter")?;

        self.interpreter = Some(Arc::new(Mutex::new(child)));

        // Wait for ready signal
        std::thread::sleep(std::time::Duration::from_millis(500));
        
        Ok(())
    }

    pub fn execute_code(&mut self, code: &str) -> Result<String> {
        // Start interpreter if not already running
        if self.interpreter.is_none() {
            self.start_interpreter()?;
        }

        let interpreter = self.interpreter
            .as_ref()
            .context("No interpreter running")?;

        let mut interpreter = interpreter.lock().unwrap();

        // Prepare code for execution
        let exec_code = format!(
            "print(execute_cell({}))\n",
            serde_json::to_string(code)?
        );

        // Send code to interpreter
        if let Some(stdin) = interpreter.stdin.as_mut() {
            stdin.write_all(exec_code.as_bytes())?;
            stdin.flush()?;
        }

        // Read output
        let mut output = String::new();
        if let Some(stdout) = interpreter.stdout.as_mut() {
            let mut reader = BufReader::new(stdout);
            let mut line = String::new();
            
            // Read until we get a complete JSON response
            loop {
                line.clear();
                reader.read_line(&mut line)?;
                
                if line.trim().starts_with('{') && line.trim().ends_with('}') {
                    output = line.trim().to_string();
                    break;
                }
            }
        }

        // Parse the JSON response
        if let Ok(response) = serde_json::from_str::<serde_json::Value>(&output) {
            if let Some(error) = response.get("error") {
                return Err(anyhow::anyhow!("{}", error.as_str().unwrap_or("Unknown error")));
            }
            
            let mut result = String::new();
            
            if let Some(output) = response.get("output") {
                result.push_str(output.as_str().unwrap_or(""));
            }
            
            if let Some(value) = response.get("result") {
                if !result.is_empty() {
                    result.push('\n');
                }
                result.push_str(value.as_str().unwrap_or(""));
            }
            
            Ok(result)
        } else {
            Ok(output)
        }
    }

    pub fn get_python_version(&mut self) -> Result<String> {
        self.execute_code("import sys; sys.version")
    }

    pub fn is_ready(&self) -> bool {
        self.python_executable.is_some()
    }
}
