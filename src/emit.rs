use crate::*;

pub const ABI: [&str; 6] = ["rdi", "rsi", "rdx", "rcx", "r8", "r9"];

pub struct Assembly {
    pub extrn: Vec<String>,
    pub funcs: Vec<Frame>,
}

#[derive(Clone, Debug, Default)]
pub struct Frame {
    pub name: String,
    pub argc: usize,
    pub scope: IndexMap<String, Bit>,
    pub body: IR,
}

#[derive(Clone, Debug, Default)]
pub struct Context {
    idx: usize,
    data: String,
    frame: Frame,
}

#[derive(Clone, Debug, Default)]
pub enum IR {
    Integer(i64),
    Float(f64),
    String(String),
    Cast(Bit, Box<IR>),
    Add(Bit, Box<IR>, Box<IR>),
    Sub(Bit, Box<IR>, Box<IR>),
    Mul(Bit, Box<IR>, Box<IR>),
    Div(Bit, Box<IR>, Box<IR>),
    If(Box<IR>, Box<IR>, Option<Box<IR>>),
    While(Box<IR>, Box<IR>),
    Variable(String),
    Local(String, Box<IR>),
    Read(Bit, Box<IR>),
    Write(Bit, Box<IR>, Box<IR>),
    Call(Box<IR>, Vec<(IR, Bit)>),
    Block(Vec<IR>),
    #[default]
    Null,
}

#[derive(Clone, Copy, Debug)]
pub enum Bit {
    I64,
    F64,
}

impl Assembly {
    pub fn emit(&self) -> String {
        let ctx = &mut Context::default();
        let ext = |lib| format!("\textern {lib}\n");
        let lib: String = self.extrn.iter().map(ext).collect();
        let asm: String = self.funcs.iter().map(|i| i.emit(ctx)).collect();
        let data = format!("section .data\n{}\n", ctx.data);
        format!("{data}section .text\n\tglobal main\n{lib}\n{asm}")
    }
}

impl Frame {
    pub fn emit(&self, ctx: &mut Context) -> String {
        ctx.frame = self.clone();
        let (mut ptr, mut alloc) = (8, String::new());
        let (mut idx, mut xmm) = (0, 0);
        for (i, (_, typ)) in self.scope.iter().enumerate() {
            if i == self.argc {
                break;
            }
            alloc += &match ((i as isize - 4) * 8, typ) {
                (_, Bit::F64) if xmm < 8 => format!("\tmovsd [rbp-{ptr}], xmm{xmm}\n"),
                (_, Bit::I64) if idx < 6 => format!("\tmov [rbp-{ptr}], {}\n", ABI[idx]),
                (i, Bit::F64) => format!("\tmovsd xmm0, [rbp+{i}]\n\tmovsd [rbp-{ptr}], xmm0\n"),
                (i, Bit::I64) => format!("\tmov rax, [rbp+{i}]\n\tmov [rbp-{ptr}], rax\n"),
            };
            match typ {
                Bit::I64 => idx += 1,
                Bit::F64 => xmm += 1,
            }
            ptr += 8;
        }
        let body = self.body.emit(ctx);
        let size = self.scope.len() * 8;
        let frame = format!(
            "\tpush rbp\n\tmov rbp, rsp\n\tsub rsp, {}\n",
            if size % 16 == 0 { size } else { size + 8 }
        );
        format!("{}:\n{frame}{alloc}{body}\tleave\n\tret\n\n", self.name)
    }
}

impl IR {
    pub fn emit(&self, ctx: &mut Context) -> String {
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
            ($typ: expr, $lhs: expr, $rhs: expr) => {{
                let (lhs, rhs) = ($lhs.emit(ctx), $rhs.emit(ctx));
                match $typ {
                    Bit::I64 => format!("{lhs}\tpush rax\n{rhs}\tmov r10, rax\n\tpop rax\n"),
                    Bit::F64 => {
                        let (push, pop) = (fpush!("xmm0"), fpop!("xmm0"));
                        format!("{lhs}{push}{rhs}\tmovsd xmm1, xmm0\n{pop}")
                    }
                }
            }};
        }
        macro_rules! op {
            ($op: literal, $typ: expr, $n: expr, $m: expr) => {
                match $typ {
                    Bit::I64 => spill!($typ, $n, $m) + &format!("\t{} rax, r10\n", $op),
                    Bit::F64 => spill!($typ, $n, $m) + &format!("\t{} xmm0, xmm1\n", $op),
                }
            };
        }
        match self {
            IR::Integer(0) => String::from("\txor rax, rax\n"),
            IR::Integer(i) => format!("\tmov rax, {i}\n"),
            IR::Float(0.0) => String::from("\tpxor xmm0, xmm0\n"),
            IR::Float(val) => {
                let name = format!("Float{}", label!());
                ctx.data += &format!("\t{name} dq {val:?}\n");
                format!("\tmovsd xmm0, [{name}]\n")
            }
            IR::String(val) => {
                let val = format!("\"{val}\", 0")
                    .replace("\\t", "\", 9, \"")
                    .replace("\\n", "\", 10, \"")
                    .replace("\\r", "\", 13, \"")
                    .replace("\\\"", "\", 34, \"")
                    .replace("\"\", ", "");
                let name = format!("String{}", label!());
                ctx.data += &format!("\t{name} db {val}\n");
                format!("\tmov rax, {name}\n")
            }
            IR::Cast(Bit::I64, val) => val.emit(ctx) + "\tcvtsd2si rax, xmm0\n",
            IR::Cast(Bit::F64, val) => val.emit(ctx) + "\tcvtsi2sd xmm0, rax\n",
            IR::Add(typ @ Bit::F64, n, m) => op!("addsd", typ, n, m),
            IR::Sub(typ @ Bit::F64, n, m) => op!("subsd", typ, n, m),
            IR::Mul(typ @ Bit::F64, n, m) => op!("mulsd", typ, n, m),
            IR::Div(typ @ Bit::F64, n, m) => op!("divsd", typ, n, m),
            IR::Add(typ @ Bit::I64, n, m) => op!("add", typ, n, m),
            IR::Sub(typ @ Bit::I64, n, m) => op!("sub", typ, n, m),
            IR::Mul(typ @ Bit::I64, n, m) => op!("imul", typ, n, m),
            IR::Div(typ @ _, n, m) => spill!(typ, n, m) + "\tmov rsi, r10\n\tcqo\n\tidiv rsi\n",
            IR::If(cond, then, None) => {
                let (l1, cond, then) = (label!(), cond.emit(ctx), then.emit(ctx));
                format!("{cond}\tcmp rax, 0\n\tje {l1}\n{then}{l1}:\n")
            }
            IR::If(cond, then, Some(els)) => {
                let (l1, l2) = (label!(), label!());
                let (cond, then, els) = (cond.emit(ctx), then.emit(ctx), els.emit(ctx));
                format!("{cond}\tcmp rax, 0\n\tje {l2}\n{then}\tjmp {l1}\n{l2}:\n{els}{l1}:\n")
            }
            IR::While(test, body) => {
                let (l1, l2, test, body) = (label!(), label!(), test.emit(ctx), body.emit(ctx));
                format!("{l1}:\n{test}\tcmp rax, 0\n\tje {l2}\n{body}\tjmp {l1}\n{l2}:\n")
            }
            IR::Variable(name) => {
                let Some(addr) = ctx.frame.scope.get_index_of(name) else {
                    return format!("\tlea rax, [{name}]\n");
                };
                match (ctx.frame.scope[name].clone(), (addr + 1) * 8) {
                    (Bit::I64, addr) => format!("\tmov rax, [rbp-{addr}]\n"),
                    (Bit::F64, addr) => format!("\tmovsd xmm0, [rbp-{addr}]\n"),
                }
            }
            IR::Local(name, val) => {
                let idx = ctx.frame.scope.get_index_of(name).unwrap();
                match (ctx.frame.scope[name], val.emit(ctx), (idx + 1) * 8) {
                    (Bit::I64, val, addr) => format!("{val}\tmov [rbp-{addr}], rax\n"),
                    (Bit::F64, val, addr) => format!("{val}\tmovsd [rbp-{addr}], xmm0\n"),
                }
            }
            IR::Read(Bit::I64, addr) => addr.emit(ctx) + "\tmov rax, [rax]\n",
            IR::Read(Bit::F64, addr) => addr.emit(ctx) + "\tmovsd xmm0, [rax]\n",
            IR::Write(typ @ Bit::I64, n, m) => spill!(typ, m, n) + "\tmov [r10], rax\n",
            IR::Write(typ @ Bit::F64, n, m) => spill!(typ, m, n) + "\tmovsd [r10], xmm0\n",
            IR::Call(func, args) => {
                let mut push = String::new();
                for (arg, typ) in args.iter().rev() {
                    push += &arg.emit(ctx);
                    push += &match typ {
                        Bit::I64 => String::from("\tpush rax\n"),
                        Bit::F64 => fpush!("xmm0"),
                    };
                }
                let mut mov = String::new();
                let (mut idx, mut xmm) = (0, 0);
                for (_, typ) in args.iter() {
                    match typ {
                        Bit::F64 if xmm < 8 => mov += &fpop!(format!("xmm{xmm}")),
                        Bit::I64 if idx < 6 => mov += &format!("\tpop {}\n", ABI[idx]),
                        _ => (),
                    }
                    match typ {
                        Bit::I64 => idx += 1,
                        Bit::F64 => xmm += 1,
                    }
                }
                let (func, len) = (func.emit(ctx), IR::Integer(xmm).emit(ctx));
                format!("{push}{mov}{func}\tmov r10, rax\n{len}\tcall r10\n")
            }
            IR::Block(line) => line.iter().map(|x| x.emit(ctx)).collect(),
            IR::Null => String::new(),
        }
    }
}
