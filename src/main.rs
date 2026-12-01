pub mod emit;
pub use emit::*;
pub use indexmap::{IndexMap, IndexSet, indexmap};

pub enum Expr {
    
}

fn main() {
    test();
}

fn test() {
    let inc = Frame {
        name: "inc".to_string(),
        argc: 1,
        body: IR::Block(vec![
            IR::Local("y".to_string(), Box::new(IR::Float(0.1))),
            IR::Add(
                Type::Float,
                Box::new(IR::Variable("y".to_string())),
                Box::new(IR::Variable("x".to_string())),
            ),
        ]),
        scope: indexmap! {
            "x".to_string() => Type::Float,
            "y".to_string() => Type::Float,
        },
    };
    let main = Frame {
        name: "main".to_string(),
        argc: 0,
        body: IR::Block(vec![
            IR::Call(
                Box::new(IR::Variable("printf".to_string())),
                vec![
                    (IR::String("%g - %ld\\n".to_string()), Type::Integer),
                    (
                        IR::Call(
                            Box::new(IR::Variable("inc".to_string())),
                            vec![(IR::Float(5.3), Type::Integer)],
                        ),
                        Type::Float,
                    ),
                    (IR::Integer(35), Type::Integer),
                ],
            ),
            IR::Div(
                Type::Integer,
                Box::new(IR::Integer(35)),
                Box::new(IR::Integer(5)),
            ),
        ]),
        scope: indexmap! {},
    };
    let asm = Assembly {
        extrn: vec!["printf".to_owned()],
        funcs: vec![main, inc],
    };
    println!("{}", asm.emit());
}
