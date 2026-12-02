pub mod emit;
pub mod parse;
pub mod typ;

pub use emit::{Assembly, AssemblyBuilder, Frame, FrameBuilder, IR, Type as BasicType};

use clap::Parser;
use derive_builder::Builder;
use env_logger;
use indexmap::IndexMap;
use serde::Deserialize;
use std::{
    fs::{File, read_to_string},
    io::Write,
    path::PathBuf,
};

#[derive(Clone, Debug)]
pub enum Expr {
    Integer(i64),
    Float(f64),
    String(String),
    Variable(String),
    Apply(Box<Expr>, Vec<Expr>),
    Add(Box<Expr>, Box<Expr>),
    Bind(Box<Expr>, Box<Expr>, Box<Expr>),
    Type(Type),
}

#[derive(Clone, Debug, Default)]
pub struct Context {
    local: LocalContext,
    emit: IndexMap<String, Type>,
    lambda: IndexMap<(String, usize), Vec<(Vec<String>, Expr)>>,
    frame: Vec<Frame>,
}

#[derive(Clone, Debug, Default)]
pub struct LocalContext {
    lib: IndexMap<String, Type>,
    scope: IndexMap<String, (Type, usize)>,
    mangle: Vec<Type>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Type {
    Integer,
    Float,
    String,
    Extern(Box<Type>),
    Lambda(String),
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
    name: String,
    #[arg(short, long)]
    abi: String,
}
fn main() {
    env_logger::init();
    let args = Args::parse();
    let Ok(src) = read_to_string(args.name.clone()) else {
        eprintln!("Error! no source file: {}", args.name);
        return;
    };
    let Ok(abi) = read_to_string(args.abi.clone()) else {
        eprintln!("Error! no ABI file: {}", args.abi);
        return;
    };
    macro_rules! ok {
        ($val: expr) => {
            match $val {
                Ok(val) => val.clone(),
                Err(err) => panic!("Error! {err:?}"),
            }
        };
    }
    let asm = ok!(ok!(Expr::parse(&src)).compile(&abi));
    let mut path = PathBuf::from(&args.name);
    path.set_extension("asm");
    File::create(path)
        .unwrap()
        .write_all(asm.as_bytes())
        .unwrap();
}
