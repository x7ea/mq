use crate::*;

impl Expr {
    pub fn compile(&self, abi: ABIConfig) -> Result<String, CompileError> {
        let ctx = &mut Context::default();
        let main = ptr!(Expr::Apply(
            ptr!(Expr::Variable(String::from("main"))),
            Vec::default()
        ));
        Expr::Let(main.clone(), ptr!(self.clone()), main).infer(ctx)?;
        Ok(Assembly::new(ctx.extrn.clone(), map!(ctx.frame, |(_, x)| x), abi).emit())
    }

    pub fn infer(&self, ctx: &mut Context) -> Result<(Type, IR), CompileError> {
        macro_rules! op {
            ($op: ident, $n: expr, $m: expr, $ret: expr, $arg: pat) => {{
                let ((n, ir_n), (m, ir_m)) = ($n.infer(ctx)?, $m.infer(ctx)?);
                let ir = |typ: Type| IR::$op(typ.to_basic(), (ptr!(ir_n), ptr!(ir_m)));
                let overload = {
                    let func = ptr!(Expr::Variable(String::from(stringify!($op))));
                    Expr::Apply(func, vec![*$n.clone(), *$m.clone()]).infer(ctx)
                };
                overload.or_else(|overload_error| match n.unify(&m) {
                    Some(typ @ $arg) => Ok(($ret.unwrap_or(typ.clone()), ir(typ))),
                    _ => Err(overload_error),
                })
            }};
        }
        macro_rules! block {
            ($a: expr, $b: expr) => {{
                let (ret, b_ir) = $b.infer(ctx)?;
                (ret, IR::Block(vec![$a, b_ir]))
            }};
        }
        macro_rules! dict {
            ($value: expr, $key: expr) => {{
                let (Type::Class(name), value_ir) = $value.infer(ctx)? else {
                    let root = Type::Class(String::from("Object"));
                    return Err(CompileError::Expected(root));
                };
                let Some(layout) = ctx.local.table.get(&name) else {
                    return Err(CompileError::Undefined(name));
                };
                match layout.get_index_of(&$key) {
                    Some(offset) => {
                        let offset = ptr!(IR::Integer(offset as i64 * 8));
                        let addr = IR::Add(BasicType::Integer, (ptr!(value_ir), offset));
                        (layout[&$key].clone(), ptr!(addr))
                    }
                    None => return Err(CompileError::Undefined(asm!("{name}.{}", $key))),
                }
            }};
        }
        macro_rules! array {
            ($arr: expr, $idx: expr) => {
                match ($arr.infer(ctx)?, $idx.infer(ctx)?) {
                    ((Type::Array(typ, len), arr_ir), (Type::Integer, idx_ir)) => {
                        let round = ptr!(IR::Mod((ptr!(idx_ir), ptr!(IR::Integer(len as i64)))));
                        let offset = IR::Mul(BasicType::Integer, (ptr!(IR::Integer(8)), round));
                        let addr = ptr!(IR::Add(BasicType::Integer, (ptr!(arr_ir), ptr!(offset))));
                        (*typ, addr)
                    }
                    ((arr, _), (idx, _)) => return Err(CompileError::Index(arr, idx)),
                }
            };
        }
        macro_rules! read {
            ($get: ident, $value: expr, $acc: expr) => {{
                let (typ, addr) = $get!($value, $acc);
                Ok((typ.clone(), IR::Read(typ.to_basic(), addr)))
            }};
        }
        macro_rules! write {
            ($get: ident, $value: expr, $acc: expr, $update: expr, $expr: expr) => {{
                let (typ, addr) = $get!($value, $acc);
                let (update, up_ir) = $update.infer(ctx)?;
                let Some(typ) = typ.unify(&update) else {
                    return Err(CompileError::TypeMismatch(typ, update));
                };
                let (ret, expr_ir) = $expr.infer(ctx)?;
                let write_ir = IR::Write(typ.to_basic(), addr, ptr!(up_ir));
                Ok((ret, IR::Block(vec![write_ir, expr_ir])))
            }};
        }
        macro_rules! alloc {
            ($value: expr, $typ: expr) => {{
                let temp = ctx.local.var.len().to_string();
                let size = vec![
                    (BasicType::Integer, IR::Integer($value.len() as i64)),
                    (BasicType::Integer, IR::Integer(8)),
                ];
                let call = ptr!(IR::Call(ptr!(IR::Load(String::from("calloc"))), size));
                let (init, temp) = (vec![IR::Store(temp.to_owned(), call)], IR::Load(temp));
                let set: Vec<IR> = count!($value, |(offset, (typ, val))| {
                    let addr = ptr!(IR::Add(
                        BasicType::Integer,
                        (ptr!(temp.clone()), ptr!(IR::Integer(offset as i64 * 8)))
                    ));
                    IR::Write(typ.to_basic(), addr, ptr!(val.clone()))
                });
                ctx.local.var.push($typ.clone());
                ($typ, IR::Block([init, set, vec![temp]].concat()))
            }};
        }
        match self.clone() {
            Expr::Integer(i) => Ok((Type::Integer, IR::Integer(i))),
            Expr::Bool(i) => Ok((Type::Bool, IR::Integer(if i { 1 } else { 0 }))),
            Expr::Float(i) => Ok((Type::Float, IR::Float(i))),
            Expr::String(i) => Ok((Type::String, IR::String(i))),
            Expr::Add(n, m) => op!(Add, n, m, None, Type::Integer | Type::Float),
            Expr::Sub(n, m) => op!(Sub, n, m, None, Type::Integer | Type::Float),
            Expr::Mul(n, m) => op!(Mul, n, m, None, Type::Integer | Type::Float),
            Expr::Div(n, m) => op!(Div, n, m, None, Type::Integer | Type::Float),
            Expr::Eql(n, m) => op!(Eql, n, m, Some(Type::Bool), _),
            Expr::Neq(n, m) => op!(Neq, n, m, Some(Type::Bool), _),
            Expr::Grt(n, m) => op!(Grt, n, m, Some(Type::Bool), Type::Integer | Type::Float),
            Expr::Geq(n, m) => op!(Geq, n, m, Some(Type::Bool), Type::Integer | Type::Float),
            Expr::Les(n, m) => op!(Les, n, m, Some(Type::Bool), Type::Integer | Type::Float),
            Expr::Leq(n, m) => op!(Leq, n, m, Some(Type::Bool), Type::Integer | Type::Float),
            Expr::Pipeline(n, m) => Expr::Apply(m, vec![*n]).infer(ctx),
            Expr::If(cond, then, els) => {
                let (Type::Bool, cond) = cond.infer(ctx)? else {
                    return Err(CompileError::Expected(Type::Bool));
                };
                let ((n, then), (m, els)) = (then.infer(ctx)?, els.infer(ctx)?);
                let Some(typ) = n.unify(&m) else {
                    return Err(CompileError::TypeMismatch(n, m));
                };
                Ok((typ, IR::If(ptr!(cond), ptr!(then), Some(ptr!(els)))))
            }
            Expr::Variable(name) => match (ctx.local.scope.get(&name), ctx.local.lib.get(&name)) {
                (Some((typ, id)), _) => Ok((typ.clone(), IR::Load(id.to_string()))),
                (_, Some(typ)) if !ctx.extrn.contains(&name) => Ok((typ.clone(), IR::Null)),
                (_, Some(typ)) => Ok((typ.clone(), IR::Load(name))),
                (None, None) => Err(CompileError::Undefined(name.clone())),
            },
            Expr::Bind(value, bind) => {
                let Expr::Kind(bind) = bind.eval(ctx)? else {
                    return Err(CompileError::StaticEval);
                };
                let (typ, value) = value.infer(ctx)?;
                match bind.unify(&typ) {
                    Some(typ) => Ok((typ, value)),
                    _ => Err(CompileError::TypeMismatch(bind, typ)),
                }
            }
            Expr::Let(name, value, expr) => match (*name.clone(), *value) {
                (Expr::Variable(name), value) => transaction!(ctx.local.scope, {
                    let ((typ, ir), env) = (value.infer(ctx)?, &mut ctx.local);
                    if name.starts_with("_") {
                        return Ok(block!(ir, expr));
                    }
                    let id = env.var.len();
                    (env.var.push(typ.clone()), env.scope.insert(name, (typ, id)));
                    block!(IR::Store(id.to_string(), ptr!(ir)), expr)
                }),
                (Expr::Apply(name, args), value) => transaction!(ctx.local.scope, {
                    let Expr::Variable(name) = *name else {
                        return Err(CompileError::InvalidExpr);
                    };
                    let is_var = |arg: Expr| match arg {
                        Expr::Variable(arg) => Ok(arg.to_owned()),
                        _ => Err(CompileError::InvalidExpr),
                    };
                    let args: Vec<String> = remap!(args, is_var);
                    let signature = (name.clone(), args.len());
                    match ctx.define.get_mut(&signature) {
                        Some(lambda) => lambda.push((args, value)),
                        None => void!(ctx.define.insert(signature, vec![(args, value)])),
                    }
                    ctx.local.lib.insert(name.clone(), Type::Lambda(name));
                    expr.infer(ctx)?
                }),
                (Expr::String(id), bind) => transaction!(ctx.local.lib, {
                    let Expr::Kind(typ) = bind.eval(ctx)? else {
                        return Err(CompileError::StaticEval);
                    };
                    ctx.extrn.insert(id.clone());
                    ctx.local.lib.insert(id, Type::Extern(ptr!(typ)));
                    expr.infer(ctx)?
                }),
                (Expr::Member(value, key), update) => write!(dict, value, key, update, expr),
                (Expr::Index(value, idx), update) => write!(array, value, idx, update, expr),
                _ => Err(CompileError::InvalidExpr),
            },
            Expr::Apply(func, args) => {
                let lower = |(t, x): (Type, IR)| (t.to_basic(), x.clone());
                let args: Vec<(Type, IR)> = remap!(args, |x| x.infer(ctx));
                let arg_ir: Vec<(BasicType, IR)> = map!(args, lower);
                let signature = match func.infer(ctx)? {
                    (Type::Extern(typ), ir) => return Ok((*typ, IR::Call(ptr!(ir), arg_ir))),
                    (Type::Lambda(name), _phantom) => (name.clone(), args.len()),
                    (typ, _) => return Err(CompileError::Unknown(typ)),
                };
                let (name, _) = signature.clone();
                let Some(define) = ctx.define.get(&signature).cloned() else {
                    return Err(CompileError::Undefined(name));
                };
                let mut compile = |(params, body): &(Vec<String>, Expr)| {
                    let (is_closure, mut name) = (name.starts_with("_"), name.clone());
                    if !args.is_empty() {
                        let mangled = map!(args, |(typ, _)| asm!("{typ}"));
                        name = format!("{name}_{}", mangled.concat().to_lowercase());
                    };
                    let env = remap!(ctx.local.scope, |(name, _)| Expr::Variable(name).infer(ctx));
                    macro_rules! closure {
                        ($env: expr, $args: expr) => {{
                            let env = [$env.clone(), $args.clone()].concat();
                            if is_closure { env } else { $args.clone() }
                        }};
                    }
                    let (args, arg_ir) = (closure!(env, args), closure!(map!(env, lower), arg_ir));
                    if let Some(typ) = ctx.used.get(&name) {
                        return Ok((typ.clone(), IR::Call(ptr!(IR::Load(name)), arg_ir)));
                    }
                    transaction!(ctx.touch, {
                        if ctx.touch.contains(&name) {
                            ctx.used.insert(name.clone(), Type::Any);
                        }
                        ctx.touch.insert(name.clone());
                        let ((ret_typ, func_ir), scope) = transaction!(ctx.local, {
                            let params = closure!(map!(ctx.local.scope, |(id, _)| id), params);
                            (ctx.local.scope.clear(), ctx.local.var.clear());
                            for (id, (param, (typ, _))) in iter!(params).zip(args).enumerate() {
                                ctx.local.var.push(typ.clone());
                                ctx.local.scope.insert(param, (typ, id));
                            }
                            let into = |(id, typ): (usize, Type)| (id.to_string(), typ.to_basic());
                            (body.infer(ctx)?, count!(ctx.local.var, into))
                        })?;
                        let func = Frame::new(name.clone(), arg_ir.len(), scope, func_ir);
                        ctx.frame.insert(name.clone(), func);
                        ctx.used.insert(name.clone(), ret_typ.clone());
                        (ret_typ, IR::Call(ptr!(IR::Load(name)), arg_ir))
                    })
                };
                let unify = define.iter().find_map(|func| compile(func).ok());
                unify.ok_or_else(|| compile(define.last().unwrap()).unwrap_err())
            }
            Expr::New(typ, len) => {
                let (Expr::Kind(typ), Expr::Integer(len)) = (typ.eval(ctx)?, len.eval(ctx)?) else {
                    return Err(CompileError::StaticEval);
                };
                let elm = vec![Expr::Kind(typ.clone()).infer(ctx)?];
                let arr: Vec<(Type, IR)> = elm.into_iter().cycle().take(len as usize).collect();
                Ok(alloc!(arr, Type::Array(ptr!(typ.clone()), arr.len())))
            }
            Expr::Array(val) => {
                let arr: Vec<(Type, IR)> = remap!(val, |v| v.infer(ctx));
                let Some((typ, _)) = arr.first() else {
                    return Err(CompileError::EmptyArray);
                };
                match arr[1..].iter().all(|(x, _)| x == typ) {
                    true => Ok(alloc!(arr, Type::Array(ptr!(typ.clone()), arr.len()))),
                    false => Err(CompileError::InvalidExpr),
                }
            }
            Expr::Dict(name, val) => {
                let dict: Vec<(String, (Type, IR))> = remap!(val, |(k, v)| Ok((k, v.infer(ctx)?)));
                let map: IndexMap<String, Type> = count!(dict, |x| (x.1.0, x.1.1.0));
                if let Some(name) = name.clone()
                    && let Some(layout) = ctx.local.table.get(&name)
                    && *layout != map
                {
                    return Err(CompileError::Duplicate(name));
                };
                let typ = {
                    let name = name.unwrap_or(ctx.local.table.len().to_string());
                    ctx.local.table.insert(name.clone(), map);
                    Type::Class(name)
                };
                Ok(alloc!(map!(dict, |x| x.1), typ))
            }
            Expr::Index(value, idx) => read!(array, value, idx),
            Expr::Member(value, key) => read!(dict, value, key),
            Expr::SizeOf(value) => Ok(self.eval(ctx).map(|x| x.infer(ctx)).unwrap_or(
                Expr::Apply(ptr!(Expr::Variable("sizeof".into())), vec![*value]).infer(ctx),
            )?),
            typ @ Expr::TypeOf(_) => typ.eval(ctx)?.infer(ctx),
            Expr::Kind(typ) => Ok((typ, IR::Null)),
        }
    }

    fn eval(&self, ctx: &mut Context) -> Result<Expr, CompileError> {
        macro_rules! op {
            ($op: tt, $n: expr, $m: expr) => {
                match ($n.eval(ctx)?, $m.eval(ctx)?) {
                    (Expr::Integer(n), Expr::Integer(m)) => Ok(Expr::Integer(n $op m)),
                    (Expr::Kind(Type::Class(n)), Expr::Kind(Type::Class(m))) => {
                        let (env, name) = (&mut ctx.local.table, n.clone() + &m);
                        let (Some(mut layout), Some(update)) = (env.get(&n).cloned(), env.get(&m)) else {
                            return Err(CompileError::Undefined(name));
                        };
                        match stringify!($op) {
                            "+" => layout.extend(update.clone()),
                            op => return Err(CompileError::Operator(op.to_string())),
                        }
                        env.insert(name.clone(), layout);
                        Ok(Expr::Kind(Type::Class(name)))
                    },
                    (n, m) => Err(CompileError::TypeMismatch(n.infer(ctx)?.0, m.infer(ctx)?.0)),
                }
            };
        }
        match self {
            val @ (Expr::Integer(_) | Expr::Kind(_)) => Ok(val.clone()),
            Expr::Add(n, m) => op!(+, n, m),
            Expr::Sub(n, m) => op!(-, n, m),
            Expr::Mul(n, m) => op!(*, n, m),
            Expr::Div(n, m) => op!(/, n, m),
            Expr::SizeOf(value) => match value.infer(ctx)? {
                (Type::Array(_typ, size), _) => Ok(Expr::Integer(size as i64)),
                (Type::Class(name), _) => match ctx.local.table.get(&name) {
                    Some(layout) => Ok(Expr::Integer(layout.len() as i64)),
                    None => Err(CompileError::Undefined(name)),
                },
                (typ, _) => Err(CompileError::Unknown(typ)),
            },
            Expr::TypeOf(value) => Ok(Expr::Kind(value.infer(ctx)?.0)),
            _ => Err(CompileError::InvalidExpr),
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

impl Display for Type {
    fn fmt(&self, f: &mut Formatter<'_>) -> DisplayResult {
        match self {
            Type::Extern(typ) => write!(f, "E{typ}"),
            Type::Lambda(name) => write!(f, "L{name}"),
            Type::Array(typ, len) => write!(f, "A{typ}{len}"),
            Type::Class(name) => write!(f, "C{name}"),
            typ => write!(f, "{:.1}", asm!("{typ:?}")),
        }
    }
}

impl PartialEq for Type {
    fn eq(&self, other: &Type) -> bool {
        match (self, other) {
            (Type::Integer, Type::Integer)
            | (Type::Bool, Type::Bool)
            | (Type::String, Type::String)
            | (Type::Float, Type::Float)
            | (Type::Lambda(_), Type::Lambda(_))
            | (Type::None, Type::None) => true,
            (Type::Any, _) | (_, Type::Any) => true,
            (Type::Class(n), Type::Class(m)) => n == m,
            (Type::Extern(n), Type::Extern(m)) => n == m,
            (Type::Array(n, i), Type::Array(m, j)) => n == m && i == j,
            _ => false,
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
    ($x: expr, $f: expr) => {{ iter!($x).enumerate().map($f).collect() }};
}
#[macro_export]
macro_rules! map {
    ($x: expr, $f: expr) => {{ iter!($x).map($f).collect::<Vec<_>>() }};
}
#[macro_export]
macro_rules! remap {
    ($x: expr, $f: expr) => {{ iter!($x).map($f).collect::<Result<Vec<_>, _>>()? }};
}
#[macro_export]
macro_rules! iter {
    ($x: expr) => {{ $x.clone().into_iter() }};
}

#[macro_export]
macro_rules! ptr {
    ($value: expr) => {{ Box::new($value) }};
}
#[macro_export]
macro_rules! void {
    ($value: expr) => {{
        $value;
    }};
}
