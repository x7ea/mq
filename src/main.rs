pub mod emit;
pub mod parse;
pub mod typ;

pub use emit::{Assembly, AssemblyBuilder, Frame, FrameBuilder, IR, Type as BasicType};

use clap::Parser;
use derive_builder::Builder;
use env_logger;
use indexmap::IndexMap;
use serde::Deserialize;
use std::io::{Read, Write, stdin, stdout};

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
    /// 処理対象のファイル名（位置引数）
    name: String,

    /// 繰り返し回数（--count / -c）
    #[arg(short, long, default_value_t = 1)]
    count: u8,

    /// 詳細ログを表示（--verbose / -v）
    #[arg(short, long)]
    verbose: bool,
}
fn main() {
    env_logger::init();
    macro_rules! ok {
        ($val: expr) => {
            match $val {
                Ok(val) => val.clone(),
                Err(err) => panic!("Error! {err:?}"),
            }
        };
    }
    let src = {
        let mut buffer = String::new();
        ok!(stdin().read_to_string(&mut buffer));
        buffer.trim().to_owned()
    };
    let asm = ok!(ok!(Expr::parse(&src)).compile());
    ok!(stdout().write_all(asm.as_bytes()));
}
