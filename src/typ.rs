use crate::*;

impl Expr {
    pub fn compile(&self) -> Result<String, CompileError> {
        let ctx = &mut Context::default();
        let (_, ir) = self.infer(ctx)?;
        let scope = ctx.local.mangle.iter().enumerate();
        let frame = FrameBuilder::default()
            .name(String::from("main"))
            .argc(0)
            .body(ir)
            .var(scope.map(|(i, x)| (i.to_string(), x.to_basic())).collect())
            .build()
            .unwrap();
        let asm = AssemblyBuilder::default()
            .abi(toml::from_str(include_str!("../config/Linux.abi.toml")).unwrap())
            .define(vec![frame])
            .extrn(vec![String::from("printf")])
            .build()
            .unwrap();

        Ok(asm.emit())
    }

    pub fn infer(&self, ctx: &mut Context) -> Result<(Type, IR), CompileError> {
        match self.clone() {
            Expr::Integer(i) => Ok((Type::Integer, IR::Integer(i))),
            Expr::Float(i) => Ok((Type::Float, IR::Float(i))),
            Expr::String(i) => Ok((Type::String, IR::String(i))),
            Expr::Add(lhs, rhs) => match (lhs.infer(ctx)?, rhs.infer(ctx)?) {
                ((typ @ Type::Integer, ir_n), (Type::Integer, ir_m))
                | ((typ @ Type::Float, ir_n), (Type::Float, ir_m)) => Ok((
                    typ.clone(),
                    IR::Add(typ.to_basic(), Box::new(ir_n), Box::new(ir_m)),
                )),
                ((typ @ Type::Integer, ir_n), (Type::Float, ir_m))
                | ((typ @ Type::Float, ir_n), (Type::Integer, ir_m)) => Ok((
                    typ.clone(),
                    IR::Add(
                        typ.to_basic(),
                        Box::new(ir_n),
                        Box::new(IR::Cast(typ.to_basic(), Box::new(ir_m))),
                    ),
                )),
                _ => Err(CompileError::Invalid),
            },
            Expr::Variable(name) => match (ctx.local.scope.get(&name), ctx.local.lib.get(&name)) {
                (Some((typ, id)), _) => Ok((typ.clone(), IR::Variable(id.to_string()))),
                (_, Some(typ)) => Ok((typ.clone(), IR::Variable(name))),
                (None, None) => Err(CompileError::Undefined(name.clone())),
            },
            Expr::Bind(name, value, expr) => match *name {
                Expr::Variable(name) => transaction!(ctx.local, {
                    let (typ, value_ir) = value.infer(ctx)?;

                    let id = ctx.local.mangle.len();
                    ctx.local.mangle.push(typ.clone());
                    ctx.local.scope.insert(name.clone(), (typ, id));

                    let (ret, expr_ir) = expr.infer(ctx)?;
                    let bind_ir = IR::Local(id.to_string(), Box::new(value_ir));
                    (ret, IR::Block(vec![bind_ir, expr_ir]))
                }),
                Expr::Apply(name, args) => transaction!(ctx.local, {
                    let Expr::Variable(name) = *name else {
                        return Err(CompileError::Invalid);
                    };
                    let args = args.iter().map(|arg| {
                        let Expr::Variable(arg) = arg else {
                            return Err(CompileError::Invalid);
                        };
                        Ok(arg.to_owned())
                    });
                    let args: Vec<String> = args.collect::<Result<_, _>>()?;
                    ctx.lambda
                        .insert((name.clone(), args.len()), (args, *value));
                    ctx.local.lib.insert(name, Type::Lambda(name.clone()));
                    expr.infer(ctx)?
                }),
                Expr::String(name) => transaction!(ctx.local, {
                    let Expr::Type(typ) = *value else {
                        return Err(CompileError::Invalid);
                    };
                    ctx.local.lib.insert(name, Type::Extern(Box::new(typ)));
                    expr.infer(ctx)?
                }),
                _ => Err(CompileError::Invalid),
            },
            Expr::Apply(func, args) => {
                let args: Vec<(Type, IR)> = args
                    .iter()
                    .map(|x| x.infer(ctx))
                    .collect::<Result<_, _>>()?;
                match func.infer(ctx)? {
                    (Type::Extern(typ), func_ir) => Ok((
                        *typ,
                        IR::Call(
                            Box::new(func_ir),
                            args.iter()
                                .map(|(t, x)| (t.to_basic(), x.clone()))
                                .collect(),
                        ),
                    )),
                    (Type::Lambda(name), _) => {
                        let (params, body) = ctx.lambda[&(name.clone(), args.len())].clone();
                        let mangle: String = args.iter().map(|(t, _)| format!("{t:?}")).collect();
                        let (typ, func_ir) = transaction!(ctx.local, {
                            for (id, (param, (typ, _))) in params.iter().zip(&args).enumerate() {
                                ctx.local.scope.insert(param.clone(), (typ.clone(), id));
                                ctx.local.mangle.push(typ.clone());
                            }
                            body.infer(ctx)?
                        })?;
                        let name = format!("{name}_{mangle}");
                        FrameBuilder::default()
                            .name(name.clone())
                            .argc(args.len())
                            .body(func_ir);
                        Ok((
                            typ,
                            IR::Call(
                                Box::new(IR::Variable(name)),
                                args.iter()
                                    .map(|(t, x)| (t.to_basic(), x.clone()))
                                    .collect(),
                            ),
                        ))
                    }
                    _ => Err(CompileError::Invalid),
                }
            }
            Expr::Type(typ) => Ok((typ, IR::Null)),
        }
    }
}

impl Type {
    fn to_basic(&self) -> BasicType {
        match self {
            Type::Float => BasicType::Float,
            _ => BasicType::Integer,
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
