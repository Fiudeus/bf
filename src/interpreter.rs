use crate::ast::Op;
use crate::error::RuntimeError;
use std::io::{self, Read, Write};

const TAPE_SIZE: usize = 30000;

pub struct Runtime {
    tape: Vec<u8>,
    ptr: usize,
    output_buf: Vec<u8>,
}

impl Runtime {
    pub fn new() -> Self {
        Self {
            tape: vec![0; TAPE_SIZE],
            ptr: 0,
            output_buf: Vec::new(),
        }
    }
    pub fn run(&mut self, ast: &Vec<Op>) -> Result<(), RuntimeError> {
        for op in ast {
            match op {
                Op::Add(val) => {
                    self.tape[self.ptr] =
                        self.tape[self.ptr].wrapping_add_signed((*val % 256) as i8);
                }
                Op::Move(val) => {
                    let new_ptr = self.ptr as isize + *val;
                    if new_ptr < 0 || new_ptr >= TAPE_SIZE as isize {
                        return Err(RuntimeError::IndexOutOfRange(
                            "Index out of range.".to_string(),
                        ));
                    }
                    self.ptr = new_ptr as usize;
                }
                Op::Loop(loop_body) => {
                    while self.tape[self.ptr] != 0 {
                        self.run(loop_body)?;
                    }
                }
                Op::Clear => {
                    self.tape[self.ptr] = 0;
                }
                Op::Output => {
                    self.output_buf.push(self.tape[self.ptr]);
                }
                Op::Input => {
                    let mut buffer = [0u8; 1];
                    let Ok(bytes_read) = io::stdin().read(&mut buffer) else {
                        return Err(RuntimeError::FailedToRead("Failed to read.".to_string()));
                    };
                    if bytes_read != 0 {
                        self.tape[self.ptr] = buffer[0]
                    }
                }
                Op::Skip => {}
            }
        }
        Ok(())
    }
    pub fn flush_output(&mut self) -> Result<(), RuntimeError> {
        if !self.output_buf.is_empty() {
            std::io::stdout()
                .write_all(&self.output_buf)
                .map_err(|e| RuntimeError::FailedToRead(format!("Output flush error: {}", e)))?;
            self.output_buf.clear();
        }
        Ok(())
    }
}
