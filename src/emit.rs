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

#[derive(Clone, Debug, Default, Deserialize)]
pub struct ABIConfig {
    stack_alignment: usize,
    float: Convention,
    integer: Convention,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct Convention {
    register: Register,
    args: Vec<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct Register {
    accumulator: String,
    data: String,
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
    Add(Type, (Box<IR>, Box<IR>)),
    Sub(Type, (Box<IR>, Box<IR>)),
    Mul(Type, (Box<IR>, Box<IR>)),
    Div(Type, (Box<IR>, Box<IR>)),
    Eql(Type, (Box<IR>, Box<IR>)),
    Neq(Type, (Box<IR>, Box<IR>)),
    Les(Type, (Box<IR>, Box<IR>)),
    Leq(Type, (Box<IR>, Box<IR>)),
    Grt(Type, (Box<IR>, Box<IR>)),
    Geq(Type, (Box<IR>, Box<IR>)),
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

            let abi = (ctx.abi.integer.args.get(idx), ctx.abi.float.args.get(xmm));
            let rax = ctx.abi.integer.register.accumulator.clone();
            let xmm0 = ctx.abi.float.register.accumulator.clone();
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
        let align = ctx.abi.stack_alignment;
        let frame = format!(
            "\tpush rbp\n\tmov rbp, rsp\n\tsub rsp, {}\n",
            (self.var.len() * 8).div_ceil(align) * align
        );
        format!("{}:\n{frame}{alloc}{body}\tleave\n\tret\n\n", self.name)
    }
}

impl IR {
    fn emit(&self, ctx: &mut Context) -> String {
        macro_rules! reg {
            ($typ: ident) => {{
                let reg = ctx.abi.$typ.register.clone();
                (reg.accumulator.clone(), reg.data.clone())
            }};
        }
        let (rax, rdx) = reg!(integer);
        let (xmm0, xmm1) = reg!(float);
        macro_rules! label {
            () => {{
                let unique = ctx.idx;
                ctx.idx += 1;
                format!(".L{unique}")
            }};
        }
        macro_rules! asm {
            ($x: literal) => {{ format!($x) }};
        }
        macro_rules! fpush {
            ($reg: expr) => {{ format!("\tsub rsp, 8\n\tmovsd [rsp], {}\n", $reg) }};
        }
        macro_rules! fpop {
            ($reg: expr) => {{ format!("\tmovsd {}, [rsp]\n\tadd rsp, 8\n", $reg) }};
        }
        macro_rules! spill {
            ($typ: expr, $val: expr) => {{
                match ($typ, $val.0.emit(ctx), $val.1.emit(ctx)) {
                    (Type::Float, n, m) => {
                        let (push, pop) = (fpush!(xmm0), fpop!(xmm0));
                        format!("{n}{push}{m}\tmovsd {xmm1}, {xmm0}\n{pop}")
                    }
                    (_, n, m) => format!("{n}\tpush {rax}\n{m}\tmov {rdx}, {rax}\n\tpop {rax}\n"),
                }
            }};
        }
        macro_rules! op {
            ($op: expr, $typ: expr, $val: expr) => {
                match $typ {
                    Type::Integer => spill!($typ, $val) + &format!("\t{} {rax}, {rdx}\n", $op),
                    Type::Float => spill!($typ, $val) + &format!("\t{} {xmm0}, {xmm1}\n", $op),
                }
            };
        }
        macro_rules! cmp {
            ($op: expr, $typ: expr, $val: expr) => {{
                let cmp = match $typ {
                    Type::Integer => "cmp",
                    Type::Float => "comisd",
                };
                let [test, op] = [op!(cmp, $typ, $val), $op.to_string()];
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
            IR::Cast(Type::Integer, i) => i.emit(ctx) + &asm!("\tcvtsd2si {rax}, {xmm0}\n"),
            IR::Cast(Type::Float, f) => f.emit(ctx) + &asm!("\tcvtsi2sd {xmm0}, {rax}\n"),
            IR::Add(typ @ Type::Float, val) => op!("addsd", typ, val),
            IR::Sub(typ @ Type::Float, val) => op!("subsd", typ, val),
            IR::Mul(typ @ Type::Float, val) => op!("mulsd", typ, val),
            IR::Div(typ @ Type::Float, val) => op!("divsd", typ, val),
            IR::Add(typ @ Type::Integer, val) => op!("add", typ, val),
            IR::Sub(typ @ Type::Integer, val) => op!("sub", typ, val),
            IR::Mul(typ @ Type::Integer, val) => op!("imul", typ, val),
            IR::Div(typ, val) => spill!(typ, val) + &asm!("\tmov rsi, {rdx}\n\tcqo\n\tidiv rsi\n"),
            IR::Eql(typ, val) => cmp!("e", typ, val),
            IR::Neq(typ, val) => cmp!("ne", typ, val),
            IR::Les(typ, val) => cmp!("l", typ, val),
            IR::Grt(typ, val) => cmp!("g", typ, val),
            IR::Leq(typ, val) => cmp!("le", typ, val),
            IR::Geq(typ, val) => cmp!("ge", typ, val),
            IR::Or(val) => op!("or", Type::Integer, val),
            IR::And(val) => op!("and", Type::Integer, val),
            IR::Xor(val) => op!("xor", Type::Integer, val),
            IR::Not(n) => n.emit(ctx) + &format!("\tnot {rax}\n"),
            IR::If(cond, then, None) => format!(
                "{}\tcmp {rax}, 0\n\tje {l1}\n{}{l1}:\n",
                cond.emit(ctx),
                then.emit(ctx),
                l1 = label!(),
            ),
            IR::If(cond, then, Some(els)) => format!(
                "{}\tcmp {rax}, 0\n\tje {l2}\n{}\tjmp {l1}\n{l2}:\n{}{l1}:\n",
                cond.emit(ctx),
                then.emit(ctx),
                els.emit(ctx),
                l1 = label!(),
                l2 = label!()
            ),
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
                Type::Integer => spill!(Type::Integer, (m, n)) + &asm!("\tmov [{rdx}], {rax}\n"),
                Type::Float => spill!(Type::Integer, (m, n)) + &asm!("\tmovsd [{rdx}], {xmm0}\n"),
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
                    macro_rules! arg {
                        ($typ: ident) => {{ ctx.abi.$typ.args.clone() }};
                    }
                    match (typ, (arg!(integer).get(idx), arg!(float).get(xmm))) {
                        (Type::Integer, (Some(reg), _)) => mov += &format!("\tpop {reg}\n"),
                        (Type::Float, (_, Some(reg))) => mov += &fpop!(reg),
                        _ => (),
                    }
                    match typ {
                        Type::Integer => idx += 1,
                        Type::Float => xmm += 1,
                    }
                }
                let (func, len) = (func.emit(ctx), IR::Integer(xmm as i64).emit(ctx));
                format!("{push}{mov}{func}\tmov {rdx}, {rax}\n{len}\tcall {rdx}\n")
            }
            IR::Block(line) => line.iter().map(|x| x.emit(ctx)).collect(),
            IR::Null => String::new(),
        }
    }
}
