use crate::*;

struct Context {
    data: IndexSet<String>,
    idx: usize,
}

struct Frame {
    name: String,
    argc: usize,
    local: IndexMap<String, Type>,
}

pub enum IR {
    Integer(i64),
    Float(f64),
    Variable(Type, String),
    Local(Type, String, Box<IR>),
    Read(Type, Box<IR>),
    Write(Type, Box<IR>, Box<IR>),
    Call(Box<IR>, Vec<IR>),
}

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
        match self {
            IR::Integer(0) => String::from("\txor rax, rax\n"),
            IR::Integer(val) => format!("\tmov rax, {val}\n"),
            IR::Float(0.0) => String::from("\tpxor xmm0, xmm0\n"),
            IR::Float(val) => {
                let name = format!("Float{}", label!());
                ctx.data.insert(format!("\t{name} dq {val:?}\n"));
                format!("\tmovsd xmm0, [{name}]\n")
            }
        }
    }
}
