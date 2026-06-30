use crate::ast::Op;
use crate::error::CompileError;

pub fn parse(s: String) -> Result<Vec<Op>, CompileError> {
    let mut loop_buf: Vec<Vec<Op>> = Vec::new();
    let mut instructions: Vec<Op> = Vec::with_capacity(s.len());
    for ch in s.chars() {
        if ch == '[' {
            loop_buf.push(Vec::new());
        } else if ch == ']' {
            let loop_body = match loop_buf.pop() {
                Some(v) => v,
                None => {
                    return Err(CompileError::UnmatchedBracket(
                        "Unmatched closing bracket".to_string(),
                    ));
                }
            };
            let op = Op::Loop(loop_body);
            if let Some(last_loop) = loop_buf.last_mut() {
                last_loop.push(op);
            } else {
                instructions.push(op);
            }
        } else {
            let op = match ch {
                '+' => Op::Add(1),
                '-' => Op::Add(-1),
                '<' => Op::Move(-1),
                '>' => Op::Move(1),
                '.' => Op::Output,
                ',' => Op::Input,
                _ => Op::Skip,
            };
            if op != Op::Skip {
                if !loop_buf.is_empty() {
                    if let Some(last_loop) = loop_buf.last_mut() {
                        last_loop.push(op);
                    }
                } else {
                    instructions.push(op);
                }
            }
        }
    }
    if !loop_buf.is_empty() {
        return Err(CompileError::UnmatchedBracket(
            "Unmatched opening bracket".to_string(),
        ));
    }
    Ok(instructions)
}
