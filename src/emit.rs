use crate::*;

#[derive(Clone, Debug, Builder, Default)]
pub struct Assembly {
    extrn: Vec<String>,
    define: Vec<Frame>,
    abi: ABIConfig,
}

#[derive(Clone, Debug, Default, Builder)]
pub struct Frame {
    name: String,
    argc: usize,
    var: Scope,
    body: IR,
}

#[derive(Clone, Debug, Default, Builder, Deserialize)]
pub struct ABIConfig {
    name: String,
    #[serde(rename = "architecture")]
    arch: String,
    #[serde(rename = "stack_alignment")]
    align: usize,
    #[serde(rename = "shadow_space")]
    space: usize,
    #[serde(rename = "integer")]
    reg: Register,
    #[serde(rename = "float")]
    xmm: Register,
}

#[derive(Clone, Debug, Default, Builder, Deserialize)]
pub struct Register {
    args: Vec<String>,
    #[serde(rename = "accumulator")]
    ret: String,
    #[serde(rename = "data_register")]
    sub: String,
}

type Scope = IndexMap<String, Type>;

#[derive(Clone, Debug, Default)]
struct Context {
    idx: usize,
    data: String,
    frame: Frame,
    abi: ABIConfig,
    used: IndexSet<String>,
}

#[derive(Clone, Debug, Default)]
pub enum IR {
    Integer(i64),
    Float(f64),
    String(String),
    Cast(Type, Box<IR>),
    Variable(String),
    Local(String, Box<IR>),
    Read(Type, Box<IR>),
    Write(Type, Box<IR>, Box<IR>),
    Call(Box<IR>, Vec<(Type, IR)>),
    Block(Vec<IR>),
    #[default]
    Null,
    Add(Type, Box<IR>, Box<IR>),
    Sub(Type, Box<IR>, Box<IR>),
    Mul(Type, Box<IR>, Box<IR>),
    Div(Type, Box<IR>, Box<IR>),
    Eql(Type, Box<IR>, Box<IR>),
    Neq(Type, Box<IR>, Box<IR>),
    Les(Type, Box<IR>, Box<IR>),
    Leq(Type, Box<IR>, Box<IR>),
    Grt(Type, Box<IR>, Box<IR>),
    Geq(Type, Box<IR>, Box<IR>),
    Or(Box<IR>, Box<IR>),
    And(Box<IR>, Box<IR>),
    Xor(Box<IR>, Box<IR>),
    Not(Box<IR>),
    If(Box<IR>, Box<IR>, Option<Box<IR>>),
    While(Box<IR>, Box<IR>),
}

#[derive(Clone, Copy, Debug)]
pub enum Type {
    Integer,
    Float,
}

impl Assembly {
    pub fn emit(&self) -> String {
        log::info!("Compile with \"{}\" for {}", self.abi.name, self.abi.arch);

        let ctx = &mut Context::default();
        ctx.abi = self.abi.clone();

        let ext = |lib| format!("\textern {lib}\n");
        let lib: String = self.extrn.iter().map(ext).collect();
        let asm: String = self.define.iter().map(|i| i.emit(ctx)).collect();

        let data = format!("section .data\n{}\n", ctx.data);
        format!("{data}section .text\n\tglobal main\n{lib}\n{asm}")
    }
}

impl Frame {
    fn emit(&self, ctx: &mut Context) -> String {
        log::info!("Function @{}({}) {:?}", self.name, self.argc, self.var);
        if ctx.used.contains(&self.name) {
            return String::default();
        }
        ctx.used.insert(self.name.clone());
        ctx.frame = self.clone();

        let (mut ptr, mut alloc) = (8, String::new());
        let (mut idx, mut xmm) = (0, 0);
        for (i, (_, typ)) in self.var.iter().enumerate() {
            if i == self.argc {
                break;
            }
            let abi = (ctx.abi.reg.args.get(idx), ctx.abi.xmm.args.get(xmm));
            let (rax, xmm0) = (ctx.abi.reg.ret.clone(), ctx.abi.xmm.ret.clone());
            alloc += &match ((i as isize - 4) * 8, typ, abi) {
                (_, Type::Integer, (Some(reg), _)) => format!("\tmov [rbp-{ptr}], {reg}\n"),
                (_, Type::Float, (_, Some(xmm))) => format!("\tmovsd [rbp-{ptr}], {xmm}\n"),
                (i, typ, _) => match typ {
                    Type::Integer => format!("\tmov {rax}, [rbp+{i}]\n\tmov [rbp-{ptr}], {rax}\n"),
                    _ => format!("\tmovsd {xmm0}, [rbp+{i}]\n\tmovsd [rbp-{ptr}], {xmm0}\n"),
                },
            };
            match typ {
                Type::Integer => idx += 1,
                Type::Float => xmm += 1,
            }
            ptr += 8;
        }
        let body = self.body.emit(ctx);
        let frame = format!(
            "\tpush rbp\n\tmov rbp, rsp\n\tsub rsp, {}\n",
            (self.var.len() * 8).div_ceil(ctx.abi.align) * ctx.abi.align
        );
        format!("{}:\n{frame}{alloc}{body}\tleave\n\tret\n\n", self.name)
    }
}

impl IR {
    fn emit(&self, ctx: &mut Context) -> String {
        let (rax, rdx) = (ctx.abi.reg.ret.clone(), ctx.abi.reg.sub.clone());
        let (xmm0, xmm1) = (ctx.abi.xmm.ret.clone(), ctx.abi.xmm.sub.clone());
        macro_rules! label {
            () => {{
                let unique = ctx.idx;
                ctx.idx += 1;
                format!(".L{unique}")
            }};
        }
        macro_rules! fpush {
            ($reg: expr) => {{ format!("\tsub rsp, 8\n\tmovsd [rsp], {}\n", $reg) }};
        }
        macro_rules! fpop {
            ($reg: expr) => {{ format!("\tmovsd {}, [rsp]\n\tadd rsp, 8\n", $reg) }};
        }
        macro_rules! spill {
            ($typ: expr, $n: expr, $m: expr) => {{
                match ($typ, $n.emit(ctx), $m.emit(ctx)) {
                    (Type::Float, n, m) => {
                        let (push, pop) = (fpush!(xmm0), fpop!(xmm0));
                        format!("{n}{push}{m}\tmovsd {xmm1}, {xmm0}\n{pop}")
                    }
                    (_, n, m) => format!("{n}\tpush {rax}\n{m}\tmov {rdx}, {rax}\n\tpop {rax}\n"),
                }
            }};
        }
        macro_rules! op {
            ($op: expr, $typ: expr, $n: expr, $m: expr) => {
                match $typ {
                    Type::Integer => spill!($typ, $n, $m) + &format!("\t{} {rax}, {rdx}\n", $op),
                    Type::Float => spill!($typ, $n, $m) + &format!("\t{} {xmm0}, {xmm1}\n", $op),
                }
            };
        }
        macro_rules! cmp {
            ($op: expr, $typ: expr, $n: expr, $m: expr) => {{
                let cmp = match $typ {
                    Type::Integer => "cmp",
                    Type::Float => "comisd",
                };
                let [test, op] = [op!(cmp, $typ, $n, $m), $op.to_string()];
                format!("{test}\tset{op} al\n\tmovzx {rax}, al\n")
            }};
        }
        match self {
            IR::Integer(0) => format!("\txor {rax}, {rax}\n"),
            IR::Integer(value) => format!("\tmov {rax}, {value}\n"),
            IR::Float(0.0) => format!("\tpxor {xmm0}, {xmm0}\n"),
            IR::Float(value) => {
                let name = format!("Float{}", label!());
                ctx.data += &format!("\t{name} dq {value:?}\n");
                format!("\tmovsd {xmm0}, [{name}]\n")
            }
            IR::String(val) => {
                let val = format!("\"{val}\", 0")
                    .replace("\\t", "\", 9, \"")
                    .replace("\\n", "\", 10, \"")
                    .replace("\\r", "\", 13, \"")
                    .replace("\\\"", "\", 34, \"")
                    .replace("\"\", ", "");
                let name = format!("Str{}", label!());
                ctx.data += &format!("\t{name} db {val}\n");
                format!("\tmov {rax}, {name}\n")
            }
            IR::Cast(Type::Integer, i) => i.emit(ctx) + &format!("\tcvtsd2si {rax}, {xmm0}\n"),
            IR::Cast(Type::Float, f) => f.emit(ctx) + &format!("\tcvtsi2sd {xmm0}, {rax}\n"),
            IR::Add(typ @ Type::Float, n, m) => op!("addsd", typ, n, m),
            IR::Sub(typ @ Type::Float, n, m) => op!("subsd", typ, n, m),
            IR::Mul(typ @ Type::Float, n, m) => op!("mulsd", typ, n, m),
            IR::Div(typ @ Type::Float, n, m) => op!("divsd", typ, n, m),
            IR::Add(typ @ Type::Integer, n, m) => op!("add", typ, n, m),
            IR::Sub(typ @ Type::Integer, n, m) => op!("sub", typ, n, m),
            IR::Mul(typ @ Type::Integer, n, m) => op!("imul", typ, n, m),
            IR::Div(t, n, m) => spill!(t, n, m) + &format!("\tmov rsi, {rdx}\n\tcqo\n\tidiv rsi\n"),
            IR::Eql(typ, n, m) => cmp!("e", typ, n, m),
            IR::Neq(typ, n, m) => cmp!("ne", typ, n, m),
            IR::Les(typ, n, m) => cmp!("l", typ, n, m),
            IR::Grt(typ, n, m) => cmp!("g", typ, n, m),
            IR::Leq(typ, n, m) => cmp!("le", typ, n, m),
            IR::Geq(typ, n, m) => cmp!("ge", typ, n, m),
            IR::Or(n, m) => op!("or", Type::Integer, n, m),
            IR::And(n, m) => op!("and", Type::Integer, n, m),
            IR::Xor(n, m) => op!("xor", Type::Integer, n, m),
            IR::Not(n) => n.emit(ctx) + &format!("\tnot {rax}\n"),
            IR::If(cond, then, None) => {
                let (l1, cond, then) = (label!(), cond.emit(ctx), then.emit(ctx));
                format!("{cond}\tcmp {rax}, 0\n\tje {l1}\n{then}{l1}:\n")
            }
            IR::If(cond, then, Some(els)) => {
                let (l1, l2) = (label!(), label!());
                let (cond, then, els) = (cond.emit(ctx), then.emit(ctx), els.emit(ctx));
                format!("{cond}\tcmp {rax}, 0\n\tje {l2}\n{then}\tjmp {l1}\n{l2}:\n{els}{l1}:\n")
            }
            IR::While(cond, body) => {
                let (l1, l2, cond, body) = (label!(), label!(), cond.emit(ctx), body.emit(ctx));
                format!("{l1}:\n{cond}\tcmp {rax}, 0\n\tje {l2}\n{body}\tjmp {l1}\n{l2}:\n")
            }
            IR::Variable(name) => {
                let Some(addr) = ctx.frame.var.get_index_of(name) else {
                    return format!("\tlea {rax}, [{name}]\n");
                };
                match (ctx.frame.var[name].clone(), (addr + 1) * 8) {
                    (Type::Integer, addr) => format!("\tmov {rax}, [rbp-{addr}]\n"),
                    (Type::Float, addr) => format!("\tmovsd {xmm0}, [rbp-{addr}]\n"),
                }
            }
            IR::Local(name, value) => {
                let Some(addr) = ctx.frame.var.get_index_of(name) else {
                    return format!("\tmov [{name}], {rax}\n");
                };
                match (ctx.frame.var[name], value.emit(ctx), (addr + 1) * 8) {
                    (Type::Integer, val, addr) => format!("{val}\tmov [rbp-{addr}], {rax}\n"),
                    (Type::Float, val, addr) => format!("{val}\tmovsd [rbp-{addr}], {xmm0}\n"),
                }
            }
            IR::Read(Type::Integer, addr) => addr.emit(ctx) + &format!("\tmov {rax}, [{rax}]\n"),
            IR::Read(Type::Float, addr) => addr.emit(ctx) + &format!("\tmovsd {xmm0}, [{rax}]\n"),
            IR::Write(typ, n, m) => match typ {
                Type::Integer => spill!(typ, m, n) + &format!("\tmov [{rdx}], {rax}\n"),
                Type::Float => spill!(Type::Integer, m, n) + &format!("\tmovsd [{rdx}], {xmm0}\n"),
            },
            IR::Call(func, args) => {
                let mut push = String::new();
                for (typ, arg) in args.iter().rev() {
                    push += &arg.emit(ctx);
                    push += &match typ {
                        Type::Integer => format!("\tpush {rax}\n"),
                        Type::Float => fpush!(xmm0),
                    };
                }
                let mut mov = String::new();
                let (mut idx, mut xmm) = (0, 0);
                for (typ, _) in args.iter() {
                    match (typ, (ctx.abi.reg.args.get(idx), ctx.abi.xmm.args.get(xmm))) {
                        (Type::Float, (_, Some(xmm))) => mov += &fpop!(xmm),
                        (Type::Integer, (Some(reg), _)) => mov += &format!("\tpop {reg}\n"),
                        _ => (),
                    }
                    match typ {
                        Type::Integer => idx += 1,
                        Type::Float => xmm += 1,
                    }
                }
                let shadow_space = format!("\tsub rsp, {}\n", ((args.len().max(4) / 2) * 16) + 8);
                let (func, len) = (func.emit(ctx), IR::Integer(xmm as i64).emit(ctx));
                format!("{push}{mov}{func}\tmov {rdx}, {rax}\n{len}\tcall {rdx}\n")
            }
            IR::Block(line) => line.iter().map(|x| x.emit(ctx)).collect(),
            IR::Null => String::new(),
        }
    }
}
