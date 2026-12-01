use crate::*;

impl Expr {
    pub fn infer(&self, ctx: &mut Context) -> Result<(Type, IR), CompileError> {
        match self {
            Expr::Integer(i) => Ok((Type::Integer, IR::Integer(*i))),
        }
    }
}

pub enum CompileError {}
