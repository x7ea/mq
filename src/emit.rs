use crate::*;

struct Context {
    data: IndexSet<String>,
    var: IndexMap<String, Type>,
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
    Local(Type, String, Box<IR>),
    Read(Type, Box<IR>),
    Write(Type, Box<IR>, Box<IR>),
    Call(Box<IR>, Vec<IR>),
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
            ($reg: expr) => {{ format!("\tsub rsp, 8\n\tmovsd [rsp], xmm{}\n", $reg) }};
        }
        macro_rules! fpop {
            ($reg: expr) => {{ format!("n\tmovsd {}, [rsp]\n\tadd rsp, 8\n", $reg) }};
        }
        macro_rules! spill {
            ($typ: expr, $lhs: expr, $rhs: expr) => {{
                let (lhs, rhs) = ($lhs.emit(ctx), $rhs.emit(ctx));
                match $typ {
                    Type::Integer => format!("{lhs}\tpush rax\n{rhs}\tmov r10, rax\n\tpop rax\n"),
                    Type::Float => format!(
                        "{lhs}{push}{rhs}\tmovsd xmm1, xmm0\n{pop}",
                        push = fpush!("xmm0"),
                        pop = fpop!("xmm0")
                    ),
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
            IR::Variable(name) => {
                if let Some(addr) = ctx.var.get_index_of(&name) {
                    match (ctx.var[&name].clone(), (addr + 1) * 8) {
                        (Type::Integer, addr) => format!("\tmov rax, [rbp-{addr}]\n"),
                        (Type::Float, addr) => format!("\tmovsd xmm0, [rbp-{addr}]\n"),
                    }
                } else {
                    format!("\tlea rax, [{name}]\n")
                }
            }
            IR::Add(typ @ Type::Integer, n, m) => spill!(typ, n, m) + &format!("add rax, r10"),
            IR::Add(typ @ Type::Float, n, m) => spill!(typ, n, m) + &format!("addsd xmm0, xmm1"),
        }
    }
}
