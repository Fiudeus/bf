use std::fs;
use std::path::Path;

use crate::error::CompileError;

pub fn read_file(p: &str) -> Result<String, CompileError> {
    let path = Path::new(p);
    if path.extension().is_none_or(|ext| ext != "bf") {
        return Err(CompileError::WrongExtension("Wrong extension".to_string()));
    }
    let Ok(text) = fs::read_to_string(path) else {
        return Err(CompileError::FailedToRead(
            "Failed to read file".to_string(),
        ));
    };
    Ok(text)
}
