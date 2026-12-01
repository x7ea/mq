use crate::*;

impl Expr {
    pub fn infer(&self, ctx: &mut Context) -> Result<(Type, IR), CompileError> {
        match self.clone() {
            Expr::Integer(i) => Ok((Type::Integer, IR::Integer(i))),
            Expr::Variable(name) => match ctx.scope.get(&name) {
                Some(typ) => Ok((typ.clone(), IR::Variable(name))),
                None => Err(CompileError::Undefined(name.clone())),
            },
            Expr::Type(name, typ) => {
                if ctx.alias.contains_key(&name) {
                    return Err(CompileError::Duplicate(name));
                }
                ctx.alias.insert(name, typ);
                Ok((Type::Class(name), IR::Null))
            }
        }
    }
}

pub enum CompileError {
    Undefined(String),
    Duplicate(String),
}
