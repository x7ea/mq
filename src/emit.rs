use crate::*;

pub const ABI: [&str; 6] = ["rdi", "rsi", "rdx", "rcx", "r8", "r9"];

pub struct Assembly {
    pub extrn: Vec<String>,
    pub funcs: Vec<Frame>,
}

#[derive(Clone, Debug, Default)]
pub struct Context {
    idx: usize,
    data: String,
    frame: Frame,
}

#[derive(Clone, Debug, Default)]
pub struct Frame {
    pub name: String,
    pub argc: usize,
    pub scope: IndexMap<String, Type>,
    pub body: IR,
}

#[derive(Clone, Debug, Default)]
pub enum IR {
    Integer(i64),
    Float(f64),
    String(String),
    Cast(Type, Box<IR>),
    Add(Type, Box<IR>, Box<IR>),
    Sub(Type, Box<IR>, Box<IR>),
    Mul(Type, Box<IR>, Box<IR>),
    Div(Type, Box<IR>, Box<IR>),
    Eql(Type, Box<IR>, Box<IR>),
    NotEq(Type, Box<IR>, Box<IR>),
    LessThan(Type, Box<IR>, Box<IR>),
    LessThanEq(Type, Box<IR>, Box<IR>),
    If(Box<IR>, Box<IR>, Option<Box<IR>>),
    While(Box<IR>, Box<IR>),
    Variable(String),
    Local(String, Box<IR>),
    Read(Type, Box<IR>),
    Write(Type, Box<IR>, Box<IR>),
    Call(Box<IR>, Vec<(IR, Type)>),
    Block(Vec<IR>),
    #[default]
    Null,
}

#[derive(Clone, Copy, Debug)]
pub enum Type {
    Integer,
    Float,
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
                (_, Type::Float) if xmm < 8 => format!("\tmovsd [rbp-{ptr}], xmm{xmm}\n"),
                (_, Type::Integer) if idx < 6 => format!("\tmov [rbp-{ptr}], {}\n", ABI[idx]),
                (i, Type::Float) => format!("\tmovsd xmm0, [rbp+{i}]\n\tmovsd [rbp-{ptr}], xmm0\n"),
                (i, Type::Integer) => format!("\tmov rax, [rbp+{i}]\n\tmov [rbp-{ptr}], rax\n"),
            };
            match typ {
                Type::Integer => idx += 1,
                Type::Float => xmm += 1,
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
                    Type::Integer => format!("{lhs}\tpush rax\n{rhs}\tmov r10, rax\n\tpop rax\n"),
                    Type::Float => {
                        let (push, pop) = (fpush!("xmm0"), fpop!("xmm0"));
                        format!("{lhs}{push}{rhs}\tmovsd xmm1, xmm0\n{pop}")
                    }
                }
            }};
        }

        match self {
            IR::Integer(0) => String::from("\txor rax, rax\n"),
            IR::Integer(val) => format!("\tmov rax, {val}\n"),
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
            IR::Cast(Type::Integer, val) => val.emit(ctx) + "\tcvtsd2si rax, xmm0\n",
            IR::Cast(Type::Float, val) => val.emit(ctx) + "\tcvtsi2sd xmm0, rax\n",
            IR::Add(typ @ Type::Float, n, m) => spill!(typ, n, m) + "\taddsd xmm0, xmm1\n",
            IR::Sub(typ @ Type::Float, n, m) => spill!(typ, n, m) + "\tsubsd xmm0, xmm1\n",
            IR::Div(typ @ Type::Float, n, m) => spill!(typ, n, m) + "\timul rax, r10\n",
            IR::Equal(typ @ Type::Float, n, m) => spill!(typ, n, m) + "\tmulsd xmm0, xmm1\n",
            IR::NotEqual(typ @ Type::Float, n, m) => spill!(typ, n, m) + "\taddsd xmm0, xmm1\n",
            IR::GreaterThan(typ @ Type::Float, n, m) => spill!(typ, n, m) + "\tsubsd xmm0, xmm1\n",
            IR::GreaterThanEqual(typ @ Type::Float, n, m) => {
                spill!(typ, n, m) + "\timul rax, r10\n"
            }
            IR::Mul(typ @ Type::Float, n, m) => spill!(typ, n, m) + "\tmulsd xmm0, xmm1\n",
            IR::Add(typ @ Type::Integer, n, m) => spill!(typ, n, m) + "\tadd rax, r10\n",
            IR::Sub(typ @ Type::Integer, n, m) => spill!(typ, n, m) + "\tsub rax, r10\n",
            IR::Mul(typ @ Type::Integer, n, m) => spill!(typ, n, m) + "\timul rax, r10\n",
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
                    (Type::Integer, addr) => format!("\tmov rax, [rbp-{addr}]\n"),
                    (Type::Float, addr) => format!("\tmovsd xmm0, [rbp-{addr}]\n"),
                }
            }
            IR::Local(name, val) => {
                let idx = ctx.frame.scope.get_index_of(name).unwrap();
                match (ctx.frame.scope[name], val.emit(ctx), (idx + 1) * 8) {
                    (Type::Integer, val, addr) => format!("{val}\tmov [rbp-{addr}], rax\n"),
                    (Type::Float, val, addr) => format!("{val}\tmovsd [rbp-{addr}], xmm0\n"),
                }
            }
            IR::Read(Type::Integer, addr) => addr.emit(ctx) + "\tmov rax, [rax]\n",
            IR::Read(Type::Float, addr) => addr.emit(ctx) + "\tmovsd xmm0, [rax]\n",
            IR::Write(typ @ Type::Integer, n, m) => spill!(typ, m, n) + "\tmov [r10], rax\n",
            IR::Write(typ @ Type::Float, n, m) => spill!(typ, m, n) + "\tmovsd [r10], xmm0\n",
            IR::Call(func, args) => {
                let mut push = String::new();
                for (arg, typ) in args.iter().rev() {
                    push += &arg.emit(ctx);
                    push += &match typ {
                        Type::Integer => String::from("\tpush rax\n"),
                        Type::Float => fpush!("xmm0"),
                    };
                }
                let mut mov = String::new();
                let (mut idx, mut xmm) = (0, 0);
                for (_, typ) in args.iter() {
                    match typ {
                        Type::Float if xmm < 8 => mov += &fpop!(format!("xmm{xmm}")),
                        Type::Integer if idx < 6 => mov += &format!("\tpop {}\n", ABI[idx]),
                        _ => (),
                    }
                    match typ {
                        Type::Integer => idx += 1,
                        Type::Float => xmm += 1,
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
