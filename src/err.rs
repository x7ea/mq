pub enum CompileError {
    Undefined(String),
    Duplicate(String),
    InvalidBind,
}

pub enum ParseError {
    NotClosed(String),
    Expected(String),
}
