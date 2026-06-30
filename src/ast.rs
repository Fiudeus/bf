#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Op {
    Add(isize),
    Move(isize),
    Loop(Vec<Op>),
    Input,
    Output,
    Skip,
    Clear,
}
