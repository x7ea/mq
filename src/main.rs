pub mod emit;
pub mod parse;
pub mod typ;

use emit::{ABIConfig, Assembly, Frame, IR, Type as BasicType};

use clap::Parser;
use derive_new::new;
use indexmap::{IndexMap, IndexSet};
use serde::Deserialize;
use std::{
    fmt::{Display, Formatter, Result as DisplayResult},
    fs::{File, read_to_string},
    {io::Write, path::Path, thread::Builder},
};
use thiserror::Error;

#[derive(Clone, Debug)]
pub enum Expr {
    // Literal
    Integer(i64),
    Float(f64),
    Bool(bool),
    String(String),
    // Type
    Kind(Type),
    SizeOf(Box<Expr>),
    TypeOf(Box<Expr>),
    Bind(Box<Expr>, Box<Expr>),
    // Collection
    Array(Vec<Expr>),
    New(Box<Expr>, Box<Expr>),
    Index(Box<Expr>, Box<Expr>),
    Dict(Option<String>, IndexMap<String, Expr>),
    Member(Box<Expr>, String),
    // Reference
    Variable(String),
    Apply(Box<Expr>, Vec<Expr>),
    Let(Box<Expr>, Box<Expr>, Box<Expr>),
    If(Box<Expr>, Box<Expr>, Box<Expr>),
    // Operator
    Add(Box<Expr>, Box<Expr>),
    Sub(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
    Div(Box<Expr>, Box<Expr>),
    Eql(Box<Expr>, Box<Expr>),
    Neq(Box<Expr>, Box<Expr>),
    Les(Box<Expr>, Box<Expr>),
    Leq(Box<Expr>, Box<Expr>),
    Grt(Box<Expr>, Box<Expr>),
    Geq(Box<Expr>, Box<Expr>),
    Pipeline(Box<Expr>, Box<Expr>),
}

#[derive(Clone, Debug, Default)]
pub struct Context {
    local: LexicalScope,
    touch: IndexSet<String>,
    frame: IndexMap<String, Frame>,
    define: IndexMap<(String, usize), Vec<(Vec<String>, Expr)>>,
    used: IndexMap<String, Type>,
    extrn: IndexSet<String>,
}

#[derive(Clone, Debug, Default)]
pub struct LexicalScope {
    var: Vec<Type>,
    lib: IndexMap<String, Type>,
    scope: IndexMap<String, (Type, usize)>,
    table: IndexMap<String, IndexMap<String, Type>>,
}

#[derive(Clone, Debug, Eq, Error)]
pub enum Type {
    #[error("data store disconnected")]
    Integer,
    #[error("data store disconnected")]
    Float,
    #[error("data store disconnected")]
    String,
    #[error("data store disconnected")]
    Bool,
    #[error("data store disconnected")]
    Class(String),
    #[error("data store disconnected")]
    Array(Box<Type>, usize),
    #[error("data store disconnected")]
    Fn(Box<Type>),
    #[error("data store disconnected")]
    Lambda(String),
    #[error("None")]
    None,
    #[error("Any")]
    Any,
}

#[derive(Clone, Debug, Error)]
pub enum CompileError {
    #[error("data store disconnected")]
    Undefined(String),
    #[error("data store disconnected")]
    Mismatch(Type, Type),
    #[error("data store disconnected")]
    Expected(Type),
    #[error("unknown type {0}")]
    Unknown(Type),
    #[error("data store disconnected")]
    Invalid(Expr),
}

#[derive(Clone, Debug)]
pub enum ParseError {
    Expected(String),
    Unknown(String),
}

/// Mq Compiler
#[derive(Parser, Debug)]
#[command(version, about)]
struct Mq {
    src: String,
    #[arg(long)]
    abi: String,
}

fn main() {
    macro_rules! ok {
        ($val: expr) => {
            match $val {
                Ok(val) => val,
                Err(err) => return eprintln!("Error! {err:?}"),
            }
        };
    }
    let compile = || {
        let args = Mq::parse();
        let expr = ok!(Expr::parse(&ok!(read_to_string(&args.src))));
        let asm = ok!(expr.compile(ok!(toml::from_str(&ok!(read_to_string(args.abi))))));
        let file = Path::new(&args.src).with_extension("asm");
        ok!(ok!(File::create(file)).write_all(asm.as_bytes()));
    };
    let proc = Builder::new()
        .name("mq_compile".into())
        .stack_size(16 * 1024 * 1024)
        .spawn(compile);
    ok!(ok!(proc).join())
}
