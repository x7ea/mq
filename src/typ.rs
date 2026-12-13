use crate::*;

impl Expr {
    pub fn compile(&self, abi: ABIConfig) -> Result<String, CompileError> {
        let ctx = &mut Context::default();
        let main = ptr!(Expr::Apply(
            ptr!(Expr::Variable(String::from("main"))),
            Vec::default()
        ));
        Expr::Bind(main.clone(), ptr!(self.clone()), main).infer(ctx)?;
        Ok(Assembly::new(ctx.extrn.clone(), map!(ctx.frame, |x| x.1), abi).emit())
    }

    pub fn infer(&self, ctx: &mut Context) -> Result<(Type, IR), CompileError> {
        macro_rules! op {
            ($op: ident, $n: expr, $m: expr, $ret: expr, $arg: pat) => {{
                let ((n, ir_n), (m, ir_m)) = ($n.infer(ctx)?, $m.infer(ctx)?);
                let Some(typ @ $arg) = n.unify(&m) else {
                    let overload = ptr!(Expr::Variable(String::from(stringify!($op))));
                    return Expr::Apply(overload, vec![*$n.clone(), *$m.clone()]).infer(ctx);
                };
                let ir = IR::$op(typ.to_basic(), (ptr!(ir_n), ptr!(ir_m)));
                Ok(($ret.unwrap_or(typ.clone()), ir))
            }};
        }
        macro_rules! dict {
            ($value: expr, $key: expr) => {{
                let (Type::Class(typ), value_ir) = $value.infer(ctx)? else {
                    return Err(CompileError::Invalid);
                };
                let layout = ctx.local.table[&typ].clone();
                match layout.get_index_of(&$key) {
                    Some(offset) => {
                        let typ = layout[&$key].clone();
                        let offset = ptr!(IR::Integer(offset as i64 * 8));
                        let addr = ptr!(IR::Add(BasicType::Integer, (ptr!(value_ir), offset)));
                        (typ, addr)
                    }
                    None => return Err(CompileError::Undefined($key)),
                }
            }};
        }
        macro_rules! array {
            ($arr: expr, $idx: expr) => {
                match ($arr.infer(ctx)?, $idx.infer(ctx)?) {
                    ((Type::Array(typ), arr_ir), (idx @ Type::Integer, idx_ir)) => (*typ, {
                        let (_, len) = Expr::Member($arr, String::from("len")).infer(ctx)?;
                        let round = ptr!(IR::Mod((ptr!(idx_ir), ptr!(len))));
                        let offset = IR::Add(idx.to_basic(), (ptr!(IR::Integer(1)), round));
                        let addr = IR::Mul(idx.to_basic(), (ptr!(IR::Integer(8)), ptr!(offset)));
                        ptr!(IR::Add(BasicType::Integer, (ptr!(arr_ir), ptr!(addr))))
                    }),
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
                    return Err(CompileError::Type(typ, update));
                };
                let (ret, expr_ir) = $expr.infer(ctx)?;
                let write_ir = IR::Write(typ.to_basic(), addr, ptr!(up_ir));
                Ok((ret, IR::Block(vec![write_ir, expr_ir])))
            }};
        }
        macro_rules! init {
            ($len: expr) => {{
                let size = vec![
                    (BasicType::Integer, IR::Integer($len as i64)),
                    (BasicType::Integer, IR::Integer(8)),
                ];
                ptr!(IR::Call(ptr!(IR::Load(String::from("calloc"))), size))
            }};
        }
        macro_rules! alloc {
            ($value: expr, $typ: expr) => {{
                let temp = ctx.local.var.len().to_string();
                let init = vec![IR::Store(temp.to_owned(), init!($value.len()))];
                let set: Vec<IR> = count!($value, |(offset, (typ, val))| {
                    let addr = ptr!(IR::Add(
                        BasicType::Integer,
                        (ptr!(IR::Load(temp)), ptr!(IR::Integer(offset as i64 * 8)))
                    ));
                    IR::Write(typ.to_basic(), addr, ptr!(val.clone()))
                });
                ctx.local.var.push($typ.clone());
                ($typ, IR::Block([init, set, vec![IR::Load(temp)]].concat()))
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
                    return Err(CompileError::Invalid);
                };
                let ((n, then), (m, els)) = (then.infer(ctx)?, els.infer(ctx)?);
                let Some(typ) = n.unify(&m) else {
                    return Err(CompileError::Type(n, m));
                };
                Ok((typ, IR::If(ptr!(cond), ptr!(then), Some(ptr!(els)))))
            }
            Expr::Variable(name) => match (ctx.local.scope.get(&name), ctx.local.lib.get(&name)) {
                (Some((typ, id)), _) => Ok((typ.clone(), IR::Load(id.to_string()))),
                (_, Some(typ)) if !ctx.extrn.contains(&name) => Ok((typ.clone(), IR::Null)),
                (_, Some(typ)) => Ok((typ.clone(), IR::Load(name))),
                (None, None) => Err(CompileError::Undefined(name.clone())),
            },
            Expr::Bind(name, value, expr) => match (*name.clone(), *value) {
                (Expr::Type(bind), value) => match value.infer(ctx)? {
                    (typ, _) if bind != typ => Err(CompileError::Type(bind, typ.clone())),
                    _ => expr.infer(ctx),
                },
                (Expr::Variable(name), value) => transaction!(ctx.local.scope, {
                    let (typ, value_ir) = value.infer(ctx)?;
                    if name.starts_with("_") {
                        let (ret, expr_ir) = expr.infer(ctx)?;
                        return Ok((ret, IR::Block(vec![value_ir, expr_ir])));
                    }
                    let id = ctx.local.var.len();
                    ctx.local.var.push(typ.clone());
                    ctx.local.scope.insert(name.clone(), (typ, id));
                    let (ret, expr_ir) = expr.infer(ctx)?;
                    let bind_ir = IR::Store(id.to_string(), ptr!(value_ir));
                    (ret, IR::Block(vec![bind_ir, expr_ir]))
                }),
                (Expr::Apply(name, args), value) => transaction!(ctx.local.scope, {
                    let Expr::Variable(name) = *name else {
                        return Err(CompileError::Invalid);
                    };
                    let is_var = |arg: Expr| match arg {
                        Expr::Variable(arg) => Ok(arg.to_owned()),
                        _ => Err(CompileError::Invalid),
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
                (Expr::String(name), Expr::Type(typ)) => transaction!(ctx.local.lib, {
                    ctx.extrn.insert(name.clone());
                    ctx.local.lib.insert(name, Type::Extern(ptr!(typ)));
                    expr.infer(ctx)?
                }),
                (Expr::Member(value, key), update) => write!(dict, value, key, update, expr),
                (Expr::Index(value, idx), update) => write!(array, value, idx, update, expr),
                _ => Err(CompileError::Invalid),
            },
            Expr::Apply(func, args) => {
                let args: Vec<(Type, IR)> = remap!(args, |x| x.infer(ctx));
                let args_ir = map!(args, |(t, x)| (t.to_basic(), x.clone()));
                let name = match func.infer(ctx)? {
                    (Type::Extern(typ), ir) => return Ok((*typ, IR::Call(ptr!(ir), args_ir))),
                    (Type::Lambda(name), _phantom) => (name.clone(), args.len()),
                    _ => return Err(CompileError::Invalid),
                };
                let Some(define) = ctx.define.get(&name).cloned() else {
                    return Err(CompileError::Undefined(name.0));
                };
                let mut compile = |(params, body): &(Vec<String>, Expr)| {
                    let into = |(typ, _): (Type, _)| asm!("_{typ}");
                    let name = name.0.clone() + &map!(args, into).concat();
                    let ir = IR::Call(ptr!(IR::Load(name.clone())), args_ir.clone());
                    if let Some(typ) = ctx.used.get(&name) {
                        return Ok((typ.clone(), ir));
                    }
                    transaction!(ctx.touch, {
                        if ctx.touch.contains(&name) {
                            ctx.used.insert(name.clone(), Type::Any);
                        }
                        ctx.touch.insert(name.clone());
                        let ((typ, func_ir), scope) = transaction!(ctx.local, {
                            (ctx.local.scope.clear(), ctx.local.var.clear());
                            for (id, (param, (typ, _))) in params.iter().zip(&args).enumerate() {
                                ctx.local.scope.insert(param.clone(), (typ.clone(), id));
                                ctx.local.var.push(typ.clone());
                            }
                            let into = |x: (usize, Type)| (x.0.to_string(), x.1.to_basic());
                            (body.infer(ctx)?.clone(), count!(ctx.local.var, into))
                        })?;
                        let func = Frame::new(name.clone(), args.len(), scope, func_ir);
                        ctx.frame.insert(name.clone(), func);
                        ctx.used.insert(name, typ.clone());
                        (typ, ir)
                    })
                };
                let unify = define.iter().find_map(|x| compile(x).ok());
                unify.ok_or_else(|| compile(&define[0]).unwrap_err())
            }
            Expr::Init(typ, size) => {
                let mut arr: Vec<(Type, IR)> = remap!(val, |v| v.infer(ctx));
                let Some((typ, _)) = arr.first().cloned() else {
                    return Err(CompileError::Invalid);
                };
                arr.insert(0, (Type::Integer, IR::Integer(arr.len() as i64)));
                match arr[1..].iter().all(|(x, _)| *x == typ) {
                    true => Ok(alloc!(arr, Type::Array(ptr!(typ.clone())))),
                    false => Err(CompileError::Invalid),
                }
            }
            Expr::Array(val) => {
                let mut arr: Vec<(Type, IR)> = remap!(val, |v| v.infer(ctx));
                let Some((typ, _)) = arr.first().cloned() else {
                    return Err(CompileError::Invalid);
                };
                arr.insert(0, (Type::Integer, IR::Integer(arr.len() as i64)));
                match arr[1..].iter().all(|(x, _)| *x == typ) {
                    true => Ok(alloc!(arr, Type::Array(ptr!(typ.clone())))),
                    false => Err(CompileError::Invalid),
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
            Expr::Member(value, key) if key == "len" => match value.infer(ctx)? {
                (Type::Array(_), ir) => Ok((Type::Integer, IR::Read(BasicType::Integer, ptr!(ir)))),
                (Type::Class(name), _) => match ctx.local.table.get(&name) {
                    Some(layout) => Ok((Type::Integer, IR::Integer(layout.len() as i64))),
                    None => Err(CompileError::Undefined(name)),
                },
                (typ, _) => Err(CompileError::Type(Type::Array(ptr!(Type::Integer)), typ)),
            },
            Expr::Index(value, idx) => read!(array, value, idx),
            Expr::Member(value, key) => read!(dict, value, key),
            Expr::Type(typ) => Ok((typ, IR::Null)),
        }
    }
}

impl Display for Type {
    fn fmt(&self, f: &mut Formatter<'_>) -> DisplayResult {
        match self {
            Type::Extern(typ) => write!(f, "Extern{typ}"),
            Type::Lambda(name) => write!(f, "Lambda{}", name.to_uppercase()),
            Type::Array(typ) => write!(f, "Array{typ}"),
            Type::Class(name) => write!(f, "{name}"),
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
            | (Type::Float, Type::Float)
            | (Type::Lambda(_), Type::Lambda(_))
            | (Type::None, Type::None) => true,
            (Type::Class(n), Type::Class(m)) => n == m,
            (Type::Extern(n), Type::Extern(m)) | (Type::Array(n), Type::Array(m)) => n == m,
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
    ($x: expr, $f: expr) => {{ $x.clone().into_iter().enumerate().map($f).collect() }};
}
#[macro_export]
macro_rules! map {
    ($x: expr, $f: expr) => {{ $x.clone().into_iter().map($f).collect::<Vec<_>>() }};
}
#[macro_export]
macro_rules! remap {
    ($x: expr, $f: expr) => {{ $x.clone().into_iter().map($f).collect::<Result<_, _>>()? }};
}
#[macro_export]
macro_rules! filter {
    ($x: expr, $f: expr) => {{ $x.iter().filter($f).collect::<Vec<_>>() }};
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
