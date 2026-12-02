use crate::{IR::Variable, *};

impl Expr {
    pub fn compile(&self) -> Result<String, CompileError> {
        let ctx = &mut Context::default();
        let (_, ir) = self.infer(ctx)?;
        let scope = ctx.mangle.iter().enumerate();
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
            Expr::Variable(name) => match (ctx.scope.get(&name), ctx.lib.get(&name)) {
                (Some((typ, id)), _) => Ok((typ.clone(), IR::Variable(id.to_string()))),
                (_, Some(typ)) => Ok((typ.clone(), IR::Variable(name))),
                (None, None) => Err(CompileError::Undefined(name.clone())),
            },
            Expr::Bind(name, value, expr) => match *name {
                Expr::Variable(name) => transaction!(ctx.scope, {
                    let (typ, value_ir) = value.infer(ctx)?;

                    let id = ctx.mangle.len();
                    ctx.mangle.push(typ.clone());
                    ctx.scope.insert(name.clone(), (typ, id));

                    let (ret, expr_ir) = expr.infer(ctx)?;
                    let bind_ir = IR::Local(id.to_string(), Box::new(value_ir));
                    (ret, IR::Block(vec![bind_ir, expr_ir]))
                }),
                Expr::Apply(name, args) => transaction!(ctx.lib, {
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
                    ctx.lib.insert(name.clone(), Type::Lambda(name.clone()));
                    ctx.lambda.insert((name, args.len()), (args, *value));
                    expr.infer(ctx)?
                }),
                Expr::String(name) => transaction!(ctx.lib, {
                    let Expr::Type(typ) = *value else {
                        return Err(CompileError::Invalid);
                    };
                    ctx.lib.insert(name, Type::Extern(Box::new(typ.clone())));
                    expr.infer(ctx)?
                }),
                _ => Err(CompileError::Invalid),
            },
            Expr::Apply(func, args) => {
                let args: Vec<(BasicType, IR)> = args
                    .iter()
                    .map(|x| x.infer(ctx).map(|(t, x)| (t.to_basic(), x)))
                    .collect::<Result<_, _>>()?;
                match func.infer(ctx)? {
                    (Type::Extern(typ), func_ir) => Ok((*typ, IR::Call(Box::new(func_ir), args))),
                    (Type::Lambda(name), func_ir) => {
                        let (params, body) = ctx.lambda[&(name.clone(), args.len())].clone();
                        let mangle: String = args.iter().map(|(t, _)| format!("{t:?}")).collect();
                        let a = transaction!(ctx.mangle, {
                            transaction!(ctx.scope, {
                                transaction!(ctx.lib, {
                                    for param in params {
                                        param.mangle
                                    }
                                })
                            })
                        });
                        FrameBuilder::default()
                            .name(format!("{name}_{mangle}"))
                            .argc(args.len());
                        todo!()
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
    ($($ctx: expr)*, => $inner_process: block) => {{
        $( transaction!($ctx, $inner_process) )?
    }};
}
