pub mod emit;
pub use emit::{Assembly, Bit, IR};
pub use indexmap::{IndexMap, IndexSet, indexmap};

pub enum Expr {
    Integer(i64),
}

pub enum Typse {}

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
                Bit::Float,
                Box::new(IR::Variable("y".to_string())),
                Box::new(IR::Variable("x".to_string())),
            ),
        ]),
        scope: indexmap! {
            "x".to_string() => Bit::Float,
            "y".to_string() => Bit::Float,
        },
    };
    let main = Frame {
        name: "main".to_string(),
        argc: 0,
        body: IR::Block(vec![
            IR::Call(
                Box::new(IR::Variable("printf".to_string())),
                vec![
                    (IR::String("%g - %ld\\n".to_string()), Bit::Integer),
                    (
                        IR::Call(
                            Box::new(IR::Variable("inc".to_string())),
                            vec![(IR::Float(5.3), Bit::Integer)],
                        ),
                        Bit::Float,
                    ),
                    (IR::Integer(35), Bit::Integer),
                ],
            ),
            IR::Div(
                Bit::Integer,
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
