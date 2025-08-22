//! Logging utilities
//!
//! Provides logging functionality for the library.

use std::sync::{Arc, Mutex};
use std::io::Write;
use std::time::{SystemTime, UNIX_EPOCH};

/// Log level for messages
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum LogLevel {
    /// Debug level for detailed information
    Debug,
    
    /// Info level for general information
    Info,
    
    /// Warning level for potential issues
    Warning,
    
    /// Error level for error conditions
    Error,
    
    /// Critical level for critical errors
    Critical,
}

impl LogLevel {
    /// Convert log level to string
    pub fn as_str(&self) -> &'static str {
        match self {
            LogLevel::Debug => "DEBUG",
            LogLevel::Info => "INFO",
            LogLevel::Warning => "WARNING",
            LogLevel::Error => "ERROR",
            LogLevel::Critical => "CRITICAL",
        }
    }
}

/// Logger that handles log messages
#[derive(Clone)]
pub struct Logger {
    /// Minimum log level to display
    pub min_level: LogLevel,
    
    /// Whether to include timestamps in log messages
    pub include_timestamp: bool,
    
    /// Whether to log to stdout
    pub log_to_stdout: bool,
    
    /// File path to log to (if any)
    pub log_file_path: Option<String>,
    
    /// Output stream for the log
    output: Arc<Mutex<Option<Box<dyn Write + Send>>>>,
}

impl std::fmt::Debug for Logger {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Logger")
            .field("min_level", &self.min_level)
            .field("include_timestamp", &self.include_timestamp)
            .field("log_to_stdout", &self.log_to_stdout)
            .field("log_file_path", &self.log_file_path)
            .field("output", &"<output stream>")
            .finish()
    }
}

impl Logger {
    /// Create a new logger with default settings
    pub fn new() -> Self {
        Logger {
            min_level: LogLevel::Info,
            include_timestamp: true,
            log_to_stdout: true,
            log_file_path: None,
            output: Arc::new(Mutex::new(None)),
        }
    }
    
    /// Set the minimum log level
    pub fn with_min_level(mut self, level: LogLevel) -> Self {
        self.min_level = level;
        self
    }
    
    /// Set whether to include timestamps
    pub fn with_timestamps(mut self, include: bool) -> Self {
        self.include_timestamp = include;
        self
    }
    
    /// Set whether to log to stdout
    pub fn with_stdout(mut self, log_to_stdout: bool) -> Self {
        self.log_to_stdout = log_to_stdout;
        self
    }
    
    /// Set a file to log to
    pub fn with_log_file(mut self, path: &str) -> Result<Self, std::io::Error> {
        let file = std::fs::OpenOptions::new()
            .write(true)
            .create(true)
            .append(true)
            .open(path)?;
            
        self.log_file_path = Some(path.to_string());
        
        // Clone self before borrowing parts of it
        let output_clone = self.output.clone();
        {
            let mut output_guard = output_clone.lock().unwrap();
            *output_guard = Some(Box::new(file));
        }
        
        Ok(self)
    }
    
    /// Log a message with the specified level
    pub fn log(&self, level: LogLevel, message: &str) {
        if level < self.min_level {
            return;
        }
        
        let log_message = self.format_message(level, message);
        
        if self.log_to_stdout {
            println!("{}", log_message);
        }
        
        if let Some(output) = &mut *self.output.lock().unwrap() {
            let _ = writeln!(output, "{}", log_message);
            let _ = output.flush();
        }
    }
    
    /// Format a log message
    fn format_message(&self, level: LogLevel, message: &str) -> String {
        if self.include_timestamp {
            let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();
            format!("[{}] [{}] {}", now, level.as_str(), message)
        } else {
            format!("[{}] {}", level.as_str(), message)
        }
    }
    
    /// Log a debug message
    pub fn debug(&self, message: &str) {
        self.log(LogLevel::Debug, message);
    }
    
    /// Log an info message
    pub fn info(&self, message: &str) {
        self.log(LogLevel::Info, message);
    }
    
    /// Log a warning message
    pub fn warning(&self, message: &str) {
        self.log(LogLevel::Warning, message);
    }
    
    /// Log an error message
    pub fn error(&self, message: &str) {
        self.log(LogLevel::Error, message);
    }
    
    /// Log a critical message
    pub fn critical(&self, message: &str) {
        self.log(LogLevel::Critical, message);
    }
} 