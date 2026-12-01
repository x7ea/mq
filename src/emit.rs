use crate::*;

pub const ABI: [&str; 6] = ["rdi", "rsi", "rdx", "rcx", "r8", "r9"];

struct Context {
    data: IndexSet<String>,
    scope: IndexMap<String, Type>,
    idx: usize,
}

struct Frame {
    name: String,
    argc: usize,
}

pub enum IR {
    Add(Type, Box<IR>, Box<IR>),
    Integer(i64),
    Float(f64),
    Variable(String),
    Local(String, Box<IR>),
    Read(Type, Box<IR>),
    Write(Type, Box<IR>, Box<IR>),
    Call(Box<IR>, Vec<(IR, Type)>),
}

#[derive(Clone, Copy)]
pub enum Type {
    Integer,
    Float,
}

impl IR {
    fn emit(self, ctx: &mut Context) -> String {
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
            ($reg: expr) => {{ format!("n\tmovsd {}, [rsp]\n\tadd rsp, 8\n", $reg) }};
        }
        macro_rules! spill {
            ($typ: expr, $lhs: expr, $rhs: expr) => {{
                let (lhs, rhs) = ($lhs.emit(ctx), $rhs.emit(ctx));
                match $typ {
                    Type::Integer => format!("{lhs}\tpush rax\n{rhs}\tmov r10, rax\n\tpop rax\n"),
                    Type::Float => {
                        let (push, pop) = (fpush!("xmm0"), fpop!("xmm0"));
                        format!("{lhs}{push}{rhs}\tmovsd xmm1, xmm0\n{pop}",)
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
                ctx.data.insert(format!("\t{name} dq {val:?}\n"));
                format!("\tmovsd xmm0, [{name}]\n")
            }
            IR::Add(typ @ Type::Integer, n, m) => spill!(typ, n, m) + "add rax, r10",
            IR::Add(typ @ Type::Float, n, m) => spill!(typ, n, m) + "addsd xmm0, xmm1",
            IR::Variable(name) => {
                let Some(addr) = ctx.scope.get_index_of(&name) else {
                    return format!("\tlea rax, [{name}]\n");
                };
                match (ctx.scope[&name].clone(), (addr + 1) * 8) {
                    (Type::Integer, addr) => format!("\tmov rax, [rbp-{addr}]\n"),
                    (Type::Float, addr) => format!("\tmovsd xmm0, [rbp-{addr}]\n"),
                }
            }
            IR::Local(name, val) => {
                let idx = ctx.scope.get_index_of(&name).unwrap();
                match (ctx.scope[&name], val.emit(ctx), (idx + 1) * 8) {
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
                    push += match typ {
                        Type::Integer => "\tpush rax\n",
                        Type::Float => fpush!("xmm0").as_str(),
                    };
                }
                let mut mov = String::new();
                let (mut idx, mut xmm) = (0, 0);
                for (arg, typ) in args.iter() {
                    match typ {
                        Type::Float => {
                            (xmm < 8).then(|| mov += &fpop!(format!("xmm{xmm}")));
                            xmm += 1;
                        }
                        Type::Integer => {
                            if let Some(reg) = ABI.get(idx) {
                                mov += &format!("\tpop {reg}\n");
                            }
                            idx += 1;
                        }
                    }
                }
                let (func, len) = (emit!(func), emit!(Expr::Integer(xmm)));
                format!("{push}{mov}{func}\tmov r10, rax\n{len}\tcall r10\n")
            }
        }
    }
}
