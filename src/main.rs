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
    dbg!(Expr::parse(include_str!("../app/hello.pom")));
}

fn test() {
    let inc = IR::Block(vec![
        IR::Local("y".to_string(), Box::new(IR::Float(0.1))),
        IR::Add(
            BasicType::Float,
            Box::new(IR::Variable("y".to_string())),
            Box::new(IR::Variable("x".to_string())),
        ),
    ]);
    let func = FrameBuilder::default()
        .name(String::from("inc"))
        .argc(1)
        .var(indexmap! {
            String::from("x") => BasicType::Float,
            String::from("y") => BasicType::Float,
        })
        .body(inc)
        .build()
        .unwrap();
    let str = IR::String(String::from("Hello, %g - %ld\\n"));
    let inc = IR::Call(
        Box::new(IR::Variable(String::from("inc"))),
        vec![(BasicType::Integer, IR::Float(5.3))],
    );
    let hello = IR::Call(
        Box::new(IR::Variable(String::from("printf"))),
        vec![
            (BasicType::Integer, str),
            (BasicType::Float, inc),
            (BasicType::Integer, IR::Integer(35)),
        ],
    );
    let add = IR::If(
        Box::new(IR::Eql(
            BasicType::Float,
            Box::new(IR::Div(
                BasicType::Float,
                Box::new(IR::Float(1.)),
                Box::new(IR::Float(2.)),
            )),
            Box::new(IR::Float(0.5)),
        )),
        Box::new(IR::Div(
            BasicType::Integer,
            Box::new(IR::Integer(35)),
            Box::new(IR::Integer(5)),
        )),
        Some(Box::new(IR::Mul(
            BasicType::Integer,
            Box::new(IR::Integer(5)),
            Box::new(IR::Integer(5)),
        ))),
    );
    let main = FrameBuilder::default()
        .name(String::from("main"))
        .argc(0)
        .body(IR::Block(vec![hello, add]))
        .var(indexmap! {})
        .build()
        .unwrap();
    let asm = AssemblyBuilder::default()
        .define(vec![main, func])
        .extrn(vec!["printf".to_owned()])
        .abi(toml::from_str(include_str!("../config/linux.abi.toml")).unwrap())
        .build()
        .unwrap();

    println!("{}", asm.emit());
}
