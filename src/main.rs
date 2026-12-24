pub mod emit;
pub mod parse;
pub mod typ;

use emit::{ABIConfig, Assembly, Frame, IR, Type as BasicType};

use clap::Parser;
use derive_new::new;
use indexmap::{IndexMap, IndexSet};
use serde::Deserialize;
use std::fs::{File, read_to_string};
use std::process::exit;
use std::{io::Write, path::Path, thread::Builder};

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
    local: Lexical,
    touch: IndexSet<String>,
    extrn: IndexSet<String>,
    code: Map<Frame>,
    used: Map<Type>,
    def: Define,
}

#[derive(Clone, Debug, Default)]
pub struct Lexical {
    var: Vec<Type>,
    lib: Map<Type>,
    scope: Map<(Type, usize)>,
    table: Map<Map<Type>>,
}

type Map<T> = IndexMap<String, T>;
type Define = IndexMap<(String, usize), Vec<(Vec<String>, Expr)>>;

#[derive(Clone, Debug, Eq, Hash)]
pub enum Type {
    Integer,
    Float,
    String,
    Bool,
    Class(String),
    Array(Box<Type>, usize),
    Function(Box<Type>),
    Phantom(String),
    None,
    Any,
}

#[derive(Clone, Debug)]
pub enum CompileError {
    Undefined(String),
    Mismatch(Type, Type),
    Unknown(Type),
    Invalid,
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
        ($val: expr) => {{
            $val.unwrap_or_else(|err| {
                eprintln!("Error! {err:?}");
                exit(1)
            })
        }};
    }
    let compile = || {
        let args = Mq::parse();
        macro_rules! read {
            ($arg: ident) => {{ ok!(read_to_string(&args.$arg)) }};
        }
        let expr = ok!(Expr::parse(&read!(src)));
        let config = ok!(toml::from_str(&read!(abi)));
        let asm = ok!(expr.compile(config));

        let file = Path::new(&args.src).with_extension("asm");
        ok!(ok!(File::create(file)).write_all(asm.as_bytes()));
    };
    let proc = Builder::new()
        .name("mq_compile".into())
        .stack_size(16 * 1024 * 1024)
        .spawn(compile);
    ok!(ok!(proc).join());
}
