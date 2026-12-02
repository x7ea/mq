pub mod emit;
pub mod parse;
pub mod typ;

pub use emit::{Assembly, AssemblyBuilder, Frame, FrameBuilder, IR, Type as BasicType};

pub use derive_builder::Builder;
pub use env_logger;
pub use indexmap::{IndexMap, IndexSet, indexmap};
use serde::Deserialize;

#[derive(Clone, Debug)]
pub enum Expr {
    Integer(i64),
    Variable(String),
    Bind(Box<Expr>, Box<Expr>, Box<Expr>),
}

#[derive(Clone, Debug, Default)]
pub struct Context {
    scope: IndexMap<String, (Type, usize)>,
    mangle: Vec<Type>,
}

#[derive(Clone, Debug)]
pub enum Type {
    Integer,
    Class(String),
}

#[derive(Clone, Debug)]
pub enum CompileError {
    Undefined(String),
    Duplicate(String),
    InvalidBind,
}

#[derive(Clone, Debug)]
pub enum ParseError {
    NotClosed(String),
    Expected(String),
}

fn main() {
    env_logger::init();
    let ast = Expr::parse(include_str!("../app/hello.pom")).unwrap();
    println!("{}", ast.compile().unwrap());
}
