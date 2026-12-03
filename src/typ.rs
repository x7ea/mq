use crate::*;

impl Expr {
    pub fn compile(&self, abi: &ABIConfig) -> Result<String, CompileError> {
        let ctx = &mut Context::default();
        let main = ptr!(Expr::Apply(
            ptr!(Expr::Variable(String::from("main"))),
            vec![],
        ));
        Expr::Bind(main.clone(), ptr!(self.clone()), main).infer(ctx)?;
        let asm = AssemblyBuilder::default()
            .abi(abi.clone())
            .define(ctx.frame.clone())
            .extrn(ctx.extrn.clone().into_iter().collect())
            .build()
            .unwrap();
        Ok(asm.emit())
    }

    pub fn infer(&self, ctx: &mut Context) -> Result<(Type, IR), CompileError> {
        macro_rules! operator {
            ($op: ident, $ret: expr, $n: expr, $m: expr) => {{
                let ((n, ir_n), (m, ir_m)) = ($n.infer(ctx)?, $m.infer(ctx)?);
                match n.unify(&m) {
                    Some(typ) => Ok((
                        $ret.unwrap_or(typ.clone()),
                        IR::$op(typ.to_basic(), ptr!(ir_n), ptr!(ir_m)),
                    )),
                    None => Err(CompileError::Type(n, m)),
                }
            }};
        }
        macro_rules! logical {
            ($op: ident, $ret: expr, $n: expr, $m: expr) => {{
                let ((n, ir_n), (m, ir_m)) = ($n.infer(ctx)?, $m.infer(ctx)?);
                match n.unify(&m) {
                    Some(Type::Bool) => Ok((Type::Bool, IR::$op(ptr!(ir_n), ptr!(ir_m)))),
                    None => Err(CompileError::Type(n, m)),
                }
            }};
             ($op: ident, $ret: expr, $n: expr) => {{
                match $n.infer(ctx)? {
                    Some((Type::Bool, ir)) => Ok((Type::Bool, IR::$op(ptr!(ir)))),
                    None => Err(CompileError::Type(n, m)),
                }
            }};
        }
        macro_rules! dict {
            ($value: expr, $key: expr) => {
                match $value.infer(ctx)? {
                    (Type::Dict(layout), value_ir) => match layout.get_index_of(&$key) {
                        Some(offset) => {
                            let typ = layout[&$key].clone();
                            let offset = ptr!(IR::Integer(offset as i64 * 8));
                            let addr = ptr!(IR::Add(BasicType::Integer, ptr!(value_ir), offset));
                            (typ, addr)
                        }
                        None => return Err(CompileError::Undefined($key)),
                    },
                    (typ, _) => return Err(CompileError::Type(Type::Dict(IndexMap::new()), typ)),
                }
            };
        }
        match self.clone() {
            Expr::Integer(i) => Ok((Type::Integer, IR::Integer(i))),
            Expr::Bool(i) => Ok((Type::Bool, IR::Integer(if i { 1 } else { 0 }))),
            Expr::Float(i) => Ok((Type::Float, IR::Float(i))),
            Expr::String(i) => Ok((Type::String, IR::String(i))),
            Expr::Add(n, m) => operator!(Add, None, n, m),
            Expr::Sub(n, m) => operator!(Sub, None, n, m),
            Expr::Mul(n, m) => operator!(Mul, None, n, m),
            Expr::Div(n, m) => operator!(Div, None, n, m),
            Expr::Eql(n, m) => operator!(Eql, Some(Type::Bool), n, m),
            Expr::Neq(n, m) => operator!(Neq, Some(Type::Bool), n, m),
            Expr::Grt(n, m) => operator!(Grt, Some(Type::Bool), n, m),
            Expr::Geq(n, m) => operator!(Geq, Some(Type::Bool), n, m),
            Expr::Les(n, m) => operator!(Les, Some(Type::Bool), n, m),
            Expr::Leq(n, m) => operator!(Leq, Some(Type::Bool), n, m),
            Expr::Or(n, m) => operator!(Eql, Some(Type::Bool), n, m),
            Expr::And(n, m) => operator!(Neq, Some(Type::Bool), n, m),
            Expr::Xor(n, m) => operator!(Grt, Some(Type::Bool), n, m),
            Expr::Not(n) => operator!(Geq, Some(Type::Bool), n, m),
            Expr::If(cond, then, els) => {
                let (Type::Bool, cond) = cond.infer(ctx)? else {
                    return Err(CompileError::Invalid);
                };
                let ((n, then), (m, els)) = (then.infer(ctx)?, els.infer(ctx)?);
                let Some(typ) = n.unify(&m) else {
                    return Err(CompileError::Invalid);
                };
                Ok((typ, IR::If(ptr!(cond), ptr!(then), Some(ptr!(els)))))
            }
            Expr::Variable(name) => match (ctx.local.scope.get(&name), ctx.local.lib.get(&name)) {
                (Some((typ, id)), _) => Ok((typ.clone(), IR::Variable(id.to_string()))),
                (_, Some(typ)) if !ctx.extrn.contains(&name) => Ok((typ.clone(), IR::Null)),
                (_, Some(typ)) => Ok((typ.clone(), IR::Variable(name))),
                (None, None) => Err(CompileError::Undefined(name.clone())),
            },
            Expr::Bind(name, value, expr) => match (*name, *value) {
                (Expr::Type(bind), value) => {
                    let (typ, _) = value.infer(ctx)?;
                    if bind != typ {
                        return Err(CompileError::Type(bind, typ.clone()));
                    }
                    expr.infer(ctx)
                }
                (Expr::Variable(name), value) => transaction!(ctx.local.scope, {
                    let (typ, value_ir) = value.infer(ctx)?;
                    if name.starts_with("_") {
                        let (ret, expr_ir) = expr.infer(ctx)?;
                        return Ok((ret, IR::Block(vec![value_ir, expr_ir])));
                    }
                    let id = ctx.local.mangle.len();
                    ctx.local.mangle.push(typ.clone());
                    ctx.local.scope.insert(name.clone(), (typ, id));
                    let (ret, expr_ir) = expr.infer(ctx)?;
                    let bind_ir = IR::Local(id.to_string(), ptr!(value_ir));
                    (ret, IR::Block(vec![bind_ir, expr_ir]))
                }),
                (Expr::Member(value, key), update) => {
                    let (typ, addr) = dict!(value, key);
                    let (update, up_ir) = update.infer(ctx)?;
                    let Some(typ) = typ.unify(&update) else {
                        return Err(CompileError::Type(typ, update));
                    };
                    let (ret, expr_ir) = expr.infer(ctx)?;
                    let write_ir = IR::Write(typ.to_basic(), addr, ptr!(up_ir));
                    Ok((ret, IR::Block(vec![write_ir, expr_ir])))
                }
                (Expr::Apply(name, args), value) => transaction!(ctx.local.scope, {
                    let Expr::Variable(name) = *name else {
                        return Err(CompileError::Invalid);
                    };
                    let args: Vec<String> = remap!(args, |arg| {
                        let Expr::Variable(arg) = arg else {
                            return Err(CompileError::Invalid);
                        };
                        Ok(arg.to_owned())
                    });
                    let signature = (name.clone(), args.len());
                    if let Some(lambda) = ctx.define.get_mut(&signature) {
                        lambda.push((args, value));
                    } else {
                        ctx.define.insert(signature, vec![(args, value)]);
                    }
                    ctx.local.lib.insert(name.clone(), Type::Lambda(name));
                    expr.infer(ctx)?
                }),
                (Expr::String(name), Expr::Type(typ)) => transaction!(ctx.local.lib, {
                    ctx.extrn.insert(name.clone());
                    ctx.local.lib.insert(name, Type::Extern(Box::new(typ)));
                    expr.infer(ctx)?
                }),
                _ => Err(CompileError::Invalid),
            },
            Expr::Apply(func, args) => {
                let args: Vec<(Type, IR)> = remap!(args, |x| x.infer(ctx));
                let args_ir = map!(args, |(t, x)| (t.to_basic(), x.clone()));
                match func.infer(ctx)? {
                    (Type::Extern(typ), func_ir) => {
                        Ok((*typ, IR::Call(Box::new(func_ir), args_ir)))
                    }
                    (Type::Lambda(name), _) => {
                        let Some(define) = ctx.define.get(&(name.clone(), args.len())).cloned()
                        else {
                            return Err(CompileError::Undefined(name));
                        };
                        let compile = |(params, body): &(Vec<String>, Expr)| {
                            let mangle: String = map!(args, |(typ, _)| format!("_{typ}")).concat();
                            let name = format!("{name}{mangle}");
                            let ir = IR::Call(ptr!(IR::Variable(name.clone())), args_ir.clone());
                            if let Some(typ) = ctx.used.get(&name) {
                                return Ok((typ.clone(), ir));
                            }
                            transaction!(ctx.focus, {
                                if name == ctx.focus {
                                    ctx.used.insert(name.clone(), Type::Any);
                                }
                                ctx.focus = name.clone();
                                let ((typ, func_ir), scope) = transaction!(ctx.local, {
                                    (ctx.local.scope.clear(), ctx.local.mangle.clear());
                                    for (id, (param, (typ, _))) in
                                        params.iter().zip(&args).enumerate()
                                    {
                                        ctx.local.scope.insert(param.clone(), (typ.clone(), id));
                                        ctx.local.mangle.push(typ.clone());
                                    }
                                    let ret = body.infer(ctx)?;
                                    let into: fn((usize, &Type)) -> (String, BasicType) =
                                        |(i, typ)| (i.to_string(), typ.to_basic());
                                    (ret.clone(), count!(ctx.local.mangle, into))
                                })?;
                                let func = FrameBuilder::default()
                                    .name(name.clone())
                                    .argc(args.len())
                                    .body(func_ir)
                                    .var(scope)
                                    .build()
                                    .unwrap();
                                ctx.frame.push(func);
                                ctx.used.insert(name.clone(), typ.clone());
                                (typ, ir)
                            })
                        };
                        let tried = map!(define, compile);
                        let (unify, failed) = (
                            filter!(tried, |x| x.is_ok()),
                            filter!(tried, |x| x.is_err()),
                        );
                        unify.first().map_or_else(|| failed[0], |v| v).clone()
                    }
                    _ => Err(CompileError::Invalid),
                }
            }
            Expr::Dict(value) => {
                let dict: Vec<(String, (Type, IR))> =
                    remap!(value, |(k, v)| Ok((k.to_owned(), v.infer(ctx)?)));
                let layout: IndexMap<String, Type> =
                    count!(dict, |(_, (k, (v, _)))| (k.to_string(), v.to_owned()));

                let id = ctx.local.mangle.len();
                ctx.local.mangle.push(Type::Dict(layout.clone()));

                let size = vec![
                    (BasicType::Integer, IR::Integer(dict.len() as i64)),
                    (BasicType::Integer, IR::Integer(8)),
                ];
                let call = ptr!(IR::Call(ptr!(IR::Variable(String::from("calloc"))), size));
                let init = IR::Local(id.to_string(), call);
                let ir: Vec<IR> = count!(dict, |(offset, (_, (typ, val)))| {
                    let addr = ptr!(IR::Add(
                        BasicType::Integer,
                        ptr!(IR::Variable(id.to_string())),
                        ptr!(IR::Integer(offset as i64 * 8))
                    ));
                    IR::Write(typ.to_basic(), addr, ptr!(val.clone()))
                });
                let ir = IR::Block([vec![init], ir, vec![IR::Variable(id.to_string())]].concat());
                Ok((Type::Dict(layout), ir))
            }
            Expr::Member(value, key) => {
                let (typ, addr) = dict!(value, key);
                Ok((typ.clone(), IR::Read(typ.to_basic(), addr)))
            }
            Expr::Type(typ) => Ok((typ, IR::Null)),
        }
    }
}

use std::fmt::{Display, Formatter, Result as DisplayResult};

impl Display for Type {
    fn fmt(&self, f: &mut Formatter<'_>) -> DisplayResult {
        match self {
            Type::Dict(layout) => {
                let typ = map!(layout, |(_, x)| format!("{x}"));
                write!(f, "Dict{}", typ.concat())
            }
            Type::Extern(typ) => write!(f, "Extern{typ}"),
            Type::Lambda(name) => write!(f, "Lambda{}", name.to_uppercase()),
            typ => write!(f, "{typ:?}"),
        }
    }
}

impl PartialEq for Type {
    fn eq(&self, other: &Type) -> bool {
        match (self, other) {
            (Type::Integer, Type::Integer)
            | (Type::Bool, Type::Bool)
            | (Type::String, Type::String)
            | (Type::Float, Type::Float) => true,
            (Type::Extern(n), Type::Extern(m)) => n == m,
            (Type::Lambda(_), Type::Lambda(_)) => true,
            (Type::Any, _) | (_, Type::Any) => true,
            _ => false,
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

    fn unify(&self, other: &Type) -> Option<Type> {
        match (self, other) {
            (Type::Any, Type::Any) => None,
            (Type::Any, typ) | (typ, Type::Any) => Some(typ.clone()),
            (n, m) if n == m => Some(n.clone()),
            _ => None,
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

#[macro_export]
macro_rules! count {
    ($value: expr, $lambda: expr) => {{ $value.iter().enumerate().map($lambda).collect() }};
}
#[macro_export]
macro_rules! map {
    ($value: expr, $lambda: expr) => {{ $value.iter().map($lambda).collect::<Vec<_>>() }};
}
#[macro_export]
macro_rules! remap {
    ($value: expr, $lambda: expr) => {{ $value.iter().map($lambda).collect::<Result<Vec<_>, _>>()? }};
}
#[macro_export]
macro_rules! filter {
    ($value: expr, $lambda: expr) => {{ $value.iter().filter($lambda).collect::<Vec<_>>() }};
}
#[macro_export]
macro_rules! ptr {
    ($x: expr) => {{ Box::new($x) }};
}
