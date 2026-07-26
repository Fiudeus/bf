use crate::ast::Op;

pub fn optimize(ast: Vec<Op>) -> Vec<Op> {
    let mut new_instructions: Vec<Op> = Vec::with_capacity(ast.len());
    for op in ast {
        let op = match op {
            Op::Loop(body) => Op::Loop(optimize(body)),
            other => other,
        };
        match (new_instructions.last_mut(), op) {
            (Some(Op::Add(prev_val)), Op::Add(cur_val))
            | (Some(Op::Move(prev_val)), Op::Move(cur_val)) => {
                *prev_val += cur_val;
                if *prev_val == 0 {
                    new_instructions.pop();
                }
            }
            (_, next_op) => {
                new_instructions.push(next_op);
            }
        }
    }
    for op in new_instructions.iter_mut() {
        if *op == Op::Loop(Vec::from([Op::Add(-1)])) {
            *op = Op::Clear;
        }
    }
    new_instructions
}