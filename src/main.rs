pub mod emit;
pub mod err;
pub mod parse;
pub mod typ;

pub use emit::{Assembly, Frame, IR, Type as BasicType};
pub use err::{CompileError, ParseError};

pub use derive_builder::Builder;
pub use indexmap::{IndexMap, IndexSet, indexmap};

use crate::emit::{AssemblyBuilder, FrameBuilder};

#[derive(Clone, Debug)]
pub enum Expr {
    Integer(i64),
    Variable(String),
    Bind(Box<Expr>, Box<Expr>, Box<Expr>),
}

#[derive(Clone, Debug)]
pub struct Context {
    scope: IndexMap<String, Type>,
}

#[derive(Clone, Debug)]
pub enum Type {
    Integer,
    Class(String),
}

fn main() {
    test();
}

fn test() {
    let inc = FrameBuilder::default()
        .name(String::from("inc"))
        .argc(1)
        .var(indexmap! {
            String::from("x") => BasicType::Float,
            String::from("y") => BasicType::Float,
        })
        .body(IR::Block(vec![
            IR::Local("y".to_string(), Box::new(IR::Float(0.1))),
            IR::Add(
                BasicType::Float,
                Box::new(IR::Variable("y".to_string())),
                Box::new(IR::Variable("x".to_string())),
            ),
        ]))
        .build()
        .unwrap();
    let main = FrameBuilder::default()
        .name(String::from("main"))
        .argc(0)
        .body(IR::Block(vec![
            IR::Call(
                Box::new(IR::Variable(String::from("printf"))),
                vec![
                    (
                        IR::String(String::from("Hello, %g - %ld\\n")),
                        BasicType::Integer,
                    ),
                    (
                        IR::Call(
                            Box::new(IR::Variable(String::from("inc"))),
                            vec![(IR::Float(5.3), BasicType::Integer)],
                        ),
                        BasicType::Float,
                    ),
                    (IR::Integer(35), BasicType::Integer),
                ],
            ),
            IR::Add(
                BasicType::Integer,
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
            ),
        ]))
        .var(indexmap! {})
        .build()
        .unwrap();

    let asm = AssemblyBuilder::default()
        .define(vec![main, inc])
        .extrn(vec!["printf".to_owned()])
        .build()
        .unwrap();

    println!("{}", asm.emit());
}
