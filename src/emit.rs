use crate::*;

#[derive(new, Clone, Debug, Default)]
pub struct Assembly {
    extrn: IndexSet<String>,
    define: Vec<Frame>,
    abi: ABIConfig,
}

#[derive(new, Clone, Debug, Default)]
pub struct Frame {
    name: String,
    argc: usize,
    var: Scope,
    body: IR,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct ABIConfig {
    stack_alignment: usize,
    shadow_space: usize,
    relative_address: bool,
    integer: Convention,
    float: Convention,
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
    asm: Assembly,
    used: IndexSet<String>,
}

#[derive(Clone, Debug, Default)]
pub enum IR {
    // Immediate
    Integer(i64),
    Float(f64),
    String(String),
    // Stack frame
    Variable(String),
    Local(String, Box<IR>),
    // Heap area
    Read(Type, Box<IR>),
    Write(Type, Box<IR>, Box<IR>),
    // Control
    Block(Vec<IR>),
    Call(Box<IR>, Vec<(Type, IR)>),
    If(Box<IR>, Box<IR>, Option<Box<IR>>),
    While(Box<IR>, Box<IR>),
    // Operator
    Add(Type, Operand),
    Sub(Type, Operand),
    Mul(Type, Operand),
    Div(Type, Operand),
    Mod(Operand),
    //Compare
    Eql(Type, Operand),
    Neq(Type, Operand),
    Les(Type, Operand),
    Leq(Type, Operand),
    Grt(Type, Operand),
    Geq(Type, Operand),
    // Logical
    Or(Operand),
    And(Operand),
    Xor(Operand),
    Not(Box<IR>),
    // Others
    Cast(Type, Box<IR>),
    #[default]
    Null,
}

type Operand = (Box<IR>, Box<IR>);

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Type {
    Integer,
    Float,
}

impl Assembly {
    pub fn emit(&self) -> String {
        let ctx = &mut Context::default();
        ctx.asm = self.clone();

        let ext = |lib| asm!("\textern {lib}\n");
        let lib: String = self.extrn.iter().map(ext).collect();
        let asm: String = self.define.iter().map(|i| i.emit(ctx)).collect();

        if ctx.asm.abi.relative_address {
            let rel = map!(self.extrn, |name| asm!("\tr_{name} dq {name}\n"));
            let data = asm!("section .data\n\talign 8\n{}{}\n", rel.concat(), ctx.data);
            asm!("default rel\n{data}section .text\n\talign 16\n\tglobal main\n{lib}\n{asm}")
        } else {
            let data = asm!("section .data\n{}\n", ctx.data);
            asm!("{data}section .text\n\tglobal main\n{lib}\n{asm}")
        }
    }
}

impl Frame {
    fn emit(&self, ctx: &mut Context) -> String {
        if ctx.used.contains(&self.name) {
            return String::default();
        }
        let abi = ctx.asm.abi.clone();
        ctx.used.insert(self.name.clone());
        ctx.frame = self.clone();

        let mut offset = 16 + abi.shadow_space;
        let (mut ptr, mut alloc) = (8, String::new());
        let (mut idx, mut fdx) = (0, 0);
        for (n, (_, typ)) in self.var.iter().enumerate() {
            if n == self.argc {
                break;
            }
            let ((rax, _), (xmm0, _)) = (reg!(ctx, integer), reg!(ctx, float));
            alloc += &match (typ, (args!(ctx, n, (idx, fdx)))) {
                (Type::Integer, (Some(reg), _)) => asm!("\tmov [rbp-{ptr}], {reg}\n"),
                (Type::Float, (_, Some(reg))) => asm!("\tmovsd [rbp-{ptr}], {reg}\n"),
                (typ, _) => match (inc!(offset, 8), *typ != Type::Integer) {
                    (i, true) => asm!("\tmov {rax}, [rbp+{i}]\n\tmov [rbp-{ptr}], {rax}\n"),
                    (i, false) => asm!("\tmovsd {xmm0}, [rbp+{i}]\n\tmovsd [rbp-{ptr}], {xmm0}\n"),
                },
            };
            match typ {
                Type::Integer => idx += 1,
                Type::Float => fdx += 1,
            }
            ptr += 8;
        }
        let (name, body) = (self.name.clone(), self.body.emit(ctx));
        let frame = asm!(
            "\tpush rbp\n\tmov rbp, rsp\n\tsub rsp, {}\n",
            ceil!(self.var.len() * 8, abi.stack_alignment)
        );
        asm!("{name}:\n{frame}{alloc}{body}\tleave\n\tret\n\n")
    }
}

impl IR {
    fn emit(&self, ctx: &mut Context) -> String {
        let (rax, rdx) = reg!(ctx, integer);
        let (xmm0, xmm1) = reg!(ctx, float);
        let abi = ctx.asm.abi.clone();
        macro_rules! label {
            () => {{ asm!(".L{}", inc!(ctx.idx, 1)) }};
        }
        macro_rules! fpush {
            ($reg: expr) => {{ asm!("\tsub rsp, 8\n\tmovsd [rsp], {}\n", $reg) }};
        }
        macro_rules! fpop {
            ($reg: expr) => {{ asm!("\tmovsd {}, [rsp]\n\tadd rsp, 8\n", $reg) }};
        }
        macro_rules! spill {
            ($typ: expr, $val: expr) => {{
                match ($typ, $val.0.emit(ctx), $val.1.emit(ctx)) {
                    (Type::Float, n, m) => {
                        let (push, pop) = (fpush!(xmm0), fpop!(xmm0));
                        asm!("{n}{push}{m}\tmovsd {xmm1}, {xmm0}\n{pop}")
                    }
                    (_, n, m) => asm!("{n}\tpush {rax}\n{m}\tmov {rdx}, {rax}\n\tpop {rax}\n"),
                }
            }};
        }
        macro_rules! op {
            ($op: expr, $typ: expr, $val: expr) => {
                match $typ {
                    Type::Integer => spill!($typ, $val) + &asm!("\t{} {rax}, {rdx}\n", $op),
                    Type::Float => spill!($typ, $val) + &asm!("\t{} {xmm0}, {xmm1}\n", $op),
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
                asm!("{test}\tset{op} al\n\tmovzx {rax}, al\n")
            }};
        }
        match self {
            IR::Integer(0) => asm!("\txor {rax}, {rax}\n"),
            IR::Integer(value) => asm!("\tmov {rax}, {value}\n"),
            IR::Float(0.0) => asm!("\tpxor {xmm0}, {xmm0}\n"),
            IR::Float(value) => {
                let name = asm!("Float{}", label!());
                ctx.data += &asm!("\t{name} dq {value:?}\n");
                asm!("\tmovsd {xmm0}, [{name}]\n")
            }
            IR::String(val) => {
                let val = asm!("\"{val}\", 0")
                    .replace("\\t", "\", 9, \"")
                    .replace("\\n", "\", 10, \"")
                    .replace("\\r", "\", 13, \"")
                    .replace("\\\"", "\", 34, \"")
                    .replace("\"\", ", "");
                let name = asm!("Str{}", label!());
                ctx.data += &asm!("\t{name} db {val}\n");
                match abi.relative_address {
                    false => asm!("\tmov {rax}, {name}\n"),
                    true => asm!("\tlea {rax}, [rel {name}]\n"),
                }
            }
            IR::Cast(Type::Integer, i) => i.emit(ctx) + &asm!("\tcvtsd2si {rax}, {xmm0}\n"),
            IR::Cast(Type::Float, f) => f.emit(ctx) + &asm!("\tcvtsi2sd {xmm0}, {rax}\n"),
            IR::Add(typ @ Type::Integer, val) => op!("add", typ, val),
            IR::Sub(typ @ Type::Integer, val) => op!("sub", typ, val),
            IR::Mul(typ @ Type::Integer, val) => op!("imul", typ, val),
            IR::Add(typ @ Type::Float, val) => op!("addsd", typ, val),
            IR::Sub(typ @ Type::Float, val) => op!("subsd", typ, val),
            IR::Mul(typ @ Type::Float, val) => op!("mulsd", typ, val),
            IR::Div(typ @ Type::Float, val) => op!("divsd", typ, val),
            IR::Div(typ, val) => asm!("{}\tmov rsi, {rdx}\n\tcqo\n\tidiv rsi\n", spill!(typ, val)),
            IR::Eql(typ, val) => cmp!("e", typ, val),
            IR::Neq(typ, val) => cmp!("ne", typ, val),
            IR::Les(typ @ Type::Integer, val) => cmp!("l", typ, val),
            IR::Grt(typ @ Type::Integer, val) => cmp!("g", typ, val),
            IR::Leq(typ @ Type::Integer, val) => cmp!("le", typ, val),
            IR::Geq(typ @ Type::Integer, val) => cmp!("ge", typ, val),
            IR::Les(typ @ Type::Float, val) => cmp!("b", typ, val),
            IR::Grt(typ @ Type::Float, val) => cmp!("a", typ, val),
            IR::Leq(typ @ Type::Float, val) => cmp!("be", typ, val),
            IR::Geq(typ @ Type::Float, val) => cmp!("ae", typ, val),
            IR::Or(val) => op!("or", Type::Integer, val),
            IR::And(val) => op!("and", Type::Integer, val),
            IR::Xor(val) => op!("xor", Type::Integer, val),
            IR::Not(val) => val.emit(ctx) + &asm!("\tnot {rax}\n"),
            IR::Mod(val) => {
                let div = IR::Div(Type::Integer, val.clone()).emit(ctx);
                asm!("{div}\tadd rdx, rsi\n\tmov rax, rdx\n\tcqo\n\tidiv rsi\n\tmov rax, rdx\n")
            }
            IR::If(cond, then, None) => {
                let l1 = label!();
                let (cond, then) = (cond.emit(ctx), then.emit(ctx));
                asm!("{cond}\tcmp {rax}, 0\n\tje {l1}\n{then}{l1}:\n")
            }
            IR::If(cond, then, Some(els)) => {
                let (l1, l2) = (label!(), label!());
                let (cond, then, els) = (cond.emit(ctx), then.emit(ctx), els.emit(ctx));
                asm!("{cond}\tcmp {rax}, 0\n\tje {l2}\n{then}\tjmp {l1}\n{l2}:\n{els}{l1}:\n")
            }
            IR::While(cond, body) => {
                let (l1, l2) = (label!(), label!());
                let (cond, body) = (cond.emit(ctx), body.emit(ctx));
                asm!("{l1}:\n{cond}\tcmp {rax}, 0\n\tje {l2}\n{body}\tjmp {l1}\n{l2}:\n")
            }
            IR::Variable(name) => {
                let Some(addr) = ctx.frame.var.get_index_of(name) else {
                    match ctx.asm.abi.relative_address && ctx.asm.extrn.contains(name) {
                        true => return asm!("\tmov {rax}, [rel r_{name}]\n"),
                        false => return asm!("\tlea {rax}, [{name}]\n"),
                    };
                };
                match (ctx.frame.var[name], (addr + 1) * 8) {
                    (Type::Integer, addr) => asm!("\tmov {rax}, [rbp-{addr}]\n"),
                    (Type::Float, addr) => asm!("\tmovsd {xmm0}, [rbp-{addr}]\n"),
                }
            }
            IR::Local(name, value) => {
                let Some(addr) = ctx.frame.var.get_index_of(name) else {
                    return asm!("\tmov [{name}], {rax}\n");
                };
                match (ctx.frame.var[name], value.emit(ctx), (addr + 1) * 8) {
                    (Type::Integer, val, addr) => asm!("{val}\tmov [rbp-{addr}], {rax}\n"),
                    (Type::Float, val, addr) => asm!("{val}\tmovsd [rbp-{addr}], {xmm0}\n"),
                }
            }
            IR::Read(Type::Integer, addr) => addr.emit(ctx) + &asm!("\tmov {rax}, [{rax}]\n"),
            IR::Read(Type::Float, addr) => addr.emit(ctx) + &asm!("\tmovsd {xmm0}, [{rax}]\n"),
            IR::Write(typ, n, m) => match typ {
                Type::Integer => spill!(Type::Integer, (m, n)) + &asm!("\tmov [{rdx}], {rax}\n"),
                Type::Float => spill!(Type::Integer, (m, n)) + &asm!("\tmovsd [{rdx}], {xmm0}\n"),
            },
            IR::Call(func, args) => {
                let mut push = String::new();
                for (typ, arg) in args.iter().rev() {
                    push += &arg.emit(ctx);
                    push += &match typ {
                        Type::Integer => asm!("\tpush {rax}\n"),
                        Type::Float => fpush!(xmm0),
                    };
                }
                let mut mov = String::new();
                let (mut idx, mut fdx, mut stack) = (0, 0, 0);
                for (n, (typ, _ir)) in args.iter().enumerate() {
                    let is_shadow = || ctx.asm.abi.shadow_space != 0;
                    mov += &match (typ, (args!(ctx, n, (idx, fdx)))) {
                        (Type::Integer, (Some(reg), _unknown)) => asm!("\tpop {reg}\n"),
                        (Type::Float, (_unknown, Some(reg))) if !is_shadow() => fpop!(reg),
                        (Type::Float, (Some(i), Some(f))) => fpop!(f) + &asm!("\tmovq {i}, {f}\n"),
                        _ => (stack += 1, String::default()).1,
                    };
                    match typ {
                        Type::Integer => idx += 1,
                        Type::Float => fdx += 1,
                    }
                }
                let bytes = stack * 8;
                let shadow = ceil!(abi.shadow_space, abi.stack_alignment);
                let pad = if (shadow + bytes) % 16 != 0 { 8 } else { 0 };
                let clean = pad + bytes + shadow;

                let pad = omit!(pad != 0, asm!("\tsub rsp, {pad}\n"));
                let shadow = omit!(shadow != 0, asm!("\tsub rsp, {shadow}\n"));
                let clean = omit!(clean != 0, asm!("\tadd rsp, {clean}\n"));

                let (func, len) = (func.emit(ctx), IR::Integer(fdx as i64).emit(ctx));
                asm!("{pad}{push}{mov}{shadow}{func}\tmov {rdx}, {rax}\n{len}\tcall {rdx}\n{clean}")
            }
            IR::Block(line) => map!(line, |x| x.emit(ctx)).concat(),
            IR::Null => String::new(),
        }
    }
}

#[macro_export]
macro_rules! asm {
    ($x: literal $(, $args: expr)*) => {{ format!($x $(, $args)*) }};
}
#[macro_export]
macro_rules! ceil {
    ($x: expr, $y: expr) => {{ $x.div_ceil($y) * $y }};
}
#[macro_export]
macro_rules! omit {
    ($x: expr, $y: expr) => {{ if $x { $y } else { String::default() } }};
}
#[macro_export]
macro_rules! inc {
    ($x: expr, $y: expr) => {{
        let offset = $x;
        $x += $y;
        offset
    }};
}

#[macro_export]
macro_rules! reg {
    ($ctx: expr, $typ: ident) => {{
        let reg = $ctx.asm.abi.$typ.register.clone();
        (reg.accumulator.clone(), reg.data.clone())
    }};
}
#[macro_export]
macro_rules! is_shadow {
    ($ctx: expr) => {{ $ctx.asm.abi.shadow_space != 0 }};
}
#[macro_export]
macro_rules! args {
    ($ctx: expr, $n: expr, $idx: expr) => {{
        let abi = &$ctx.asm.abi;
        let is_shadow = || abi.shadow_space != 0;
        let (i, f) = if is_shadow() { ($n, $n) } else { $idx };
        (abi.integer.args.get(i), abi.float.args.get(f))
    }};
}
