use crate::*;

impl Expr {
    pub fn infer(&self, ctx: &mut Context) -> Result<(Type, IR), CompileError> {
        match self.clone() {
            Expr::Integer(i) => Ok((Type::Integer, IR::Integer(i))),
            Expr::Variable(name) => match ctx.scope.get(&name) {
                Some(typ) => Ok((typ.clone(), IR::Variable(name))),
                None => Err(CompileError::Undefined(name.clone())),
            },
        }
    }
}

pub enum CompileError {
    Undefined(String),
}
