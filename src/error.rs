use std::fmt;

#[derive(Debug)]
pub enum CompileError {
    UnmatchedBracket(String),
    WrongExtension(String),
    FailedToRead(String),
}
impl fmt::Display for CompileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CompileError::UnmatchedBracket(msg) => write!(f, "{}", msg),
            CompileError::WrongExtension(msg) => write!(f, "{}", msg),
            CompileError::FailedToRead(msg) => write!(f, "{}", msg),
        }
    }
}

#[derive(Debug)]
pub enum RuntimeError {
    IndexOutOfRange(String),
    FailedToRead(String),
}
impl fmt::Display for RuntimeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RuntimeError::IndexOutOfRange(msg) => write!(f, "{}", msg),
            RuntimeError::FailedToRead(msg) => write!(f, "{}", msg),
        }
    }
}
