use crate::*;

impl Expr {
    pub fn infer(&self, ctx: &mut Context) -> Result<(Type, IR), CompileError> {
        match self.clone() {
            Expr::Integer(i) => Ok((Type::Integer, IR::Integer(i))),
            Expr::Variable(name) => match ctx.scope.get(&name) {
                Some(typ) => Ok((typ.clone(), IR::Variable(name))),
                None => Err(CompileError::Undefined(name.clone())),
            },
            Expr::Bind(name, value, expr) => match *name {
                Expr::Variable(name) => transaction!(ctx.scope, {
                    let (typ, value_ir) = value.infer(ctx)?;
                    {
                        ctx.scope.insert(name.clone(), typ.clone());
                        ctx.scope.insert(name.clone(), typ);
                    }
                    let (ret, expr_ir) = expr.infer(ctx)?;
                    let bind_ir = IR::Block(vec![IR::Local(name, Box::new(value_ir)), expr_ir]);
                    (ret, bind_ir)
                }),
                _ => Err(CompileError::InvalidBind),
            },
        }
    }
}

#[macro_export]
macro_rules! transaction {
    ($ctx: expr, $inner_process: block) => {{
        let temp = $ctx.clone();
        let ret = (|| Ok::<_, CompileError>($inner_process))();
        $ctx = temp;
        ret
    }};
}
