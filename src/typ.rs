use crate::*;

impl Expr {
    pub fn infer(&self, ctx: &mut Context) -> Result<(Type, IR), CompileError> {
        match self.clone() {
            Expr::Integer(i) => Ok((Type::Integer, IR::Integer(i))),
            Expr::Variable(name) => {
                if let Some(typ) = ctx.scope.get(&name) {
                    Ok((typ.clone(), IR::Variable(name)))
                } else {
                    Err(CompileError::Undefined(name.clone()))
                }
            }
        }
    }
}

pub enum CompileError {
    Undefined(String),
}
