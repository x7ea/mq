pub mod emit;
pub mod parse;
pub mod typ;

use emit::{ABIConfig, AssemblyBuilder, Frame, FrameBuilder, IR, Type as BasicType};

use clap::Parser;
use derive_builder::Builder;
use indexmap::{IndexMap, IndexSet};
use serde::Deserialize;
use std::{
    fs::{File, read_to_string},
    io::Write,
    path::PathBuf,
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
    Dict(IndexMap<String, Expr>),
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
}

#[derive(Clone, Debug, Default)]
pub struct Context {
    touch: IndexSet<String>,
    local: LocalContext,
    frame: IndexMap<String, Frame>,
    define: IndexMap<Proto, Vec<Lambda>>,
    extrn: IndexSet<String>,
    used: IndexMap<String, Type>,
}

type Proto = (String, usize);
type Lambda = (Vec<String>, Expr);

#[derive(Clone, Debug, Default)]
pub struct LocalContext {
    lib: IndexMap<String, Type>,
    scope: IndexMap<String, (Type, usize)>,
    mangle: Vec<Type>,
}

#[derive(Clone, Debug)]
pub enum Type {
    Integer,
    Float,
    String,
    Bool,
    Extern(Box<Type>),
    Dict(IndexMap<String, Type>),
    Lambda(String),
    None,
    Any,
}

#[derive(Clone, Debug)]
pub enum CompileError {
    Undefined(String),
    Duplicate(String),
    Type(Type, Type),
    Invalid,
}

#[derive(Clone, Debug)]
pub enum ParseError {
    NotClosed(String),
    Expected(String),
    Operator(String),
}

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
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
    let args = Args::parse();

    let src = ok!(read_to_string(args.src.clone()));
    let config = ok!(read_to_string(args.abi.clone()));
    let abi = ok!(toml::from_str(&config));

    let asm = ok!(ok!(Expr::parse(&src)).compile(&abi));

    let mut path = PathBuf::from(&args.src);
    path.set_extension("asm");

    ok!(ok!(File::create(path)).write_all(asm.as_bytes()));
}
