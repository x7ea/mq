use crate::*;

impl Expr {
    pub fn infer(&self, ctx: &mut Context) -> Result<(), CompileError> {}
}

pub enum CompileError {}
