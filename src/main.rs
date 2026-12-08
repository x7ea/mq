pub mod emit;
pub mod parse;
pub mod typ;

use emit::{ABIConfig, Frame, IR, Type as BasicType};

use clap::Parser;
use derive_new::new;
use indexmap::{IndexMap, IndexSet};
use serde::Deserialize;
use std::{
    fmt::{Display, Formatter, Result as DisplayResult},
    fs::{File, read_to_string},
    io::Write,
    path::PathBuf,
    thread::Builder,
};

#[derive(Clone, Debug)]
pub enum Expr {
    // Literal
    Integer(i64),
    Float(f64),
    Bool(bool),
    String(String),
    Type(Type),
    // Collection
    Dict(Option<String>, IndexMap<String, Expr>),
    Member(Box<Expr>, String),
    // Reference
    Variable(String),
    Apply(Box<Expr>, Vec<Expr>),
    Bind(Box<Expr>, Box<Expr>, Box<Expr>),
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
    define: IndexMap<Proto, Vec<Lambda>>,
    used: IndexMap<String, Type>,
    extrn: IndexSet<String>,
}

type Proto = (String, usize);
type Lambda = (Vec<String>, Expr);

#[derive(Clone, Debug, Default)]
pub struct LexicalScope {
    var: Vec<Type>,
    lib: IndexMap<String, Type>,
    scope: IndexMap<String, (Type, usize)>,
    table: IndexMap<String, IndexMap<String, Type>>,
}

#[derive(Clone, Debug, Eq)]
pub enum Type {
    Integer,
    Float,
    String,
    Bool,
    Class(String),
    Extern(Box<Type>),
    Lambda(String),
    None,
    Any,
}

#[derive(Clone, Debug)]
pub enum CompileError {
    Undefined(String),
    Duplicate(String),
    Type(Type, Type),
    Invalid(Expr),
}

#[derive(Clone, Debug)]
pub enum ParseError {
    NotClosed(String),
    Expected(String),
    Operator(String),
    Invalid(String),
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

        let src = ok!(read_to_string(&args.src));
        let expr = ok!(Expr::parse(&src));

        let config = ok!(read_to_string(args.abi));
        let config = ok!(toml::from_str(&config));
        let asm = ok!(expr.compile(config));
        {
            let mut path = PathBuf::from(&args.src);
            path.set_extension("asm");

            let mut file = ok!(File::create(path));
            ok!(file.write_all(asm.as_bytes()));
        }
    };
    let extend = 16 * 1024 * 1024;
    let proc = Builder::new()
        .name("mq_compile".into())
        .stack_size(extend)
        .spawn(compile);
    proc.unwrap().join().unwrap()
}
