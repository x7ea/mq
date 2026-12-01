pub mod emit;
pub use emit::*;
use indexmap::indexmap;
pub use indexmap::{IndexMap, IndexSet};

fn main() {
    let add = IR::Block(vec![
        IR::Local("y".to_string(), Box::new(IR::Integer(1))),
        IR::Add(
            Type::Integer,
            Box::new(IR::Variable("y".to_string())),
            Box::new(IR::Variable("x".to_string())),
        ),
    ]);
    let call = IR::Call(
        Box::new(IR::Variable("inc".to_string())),
        vec![(IR::Integer(5), Type::Integer)],
    );
    let main = Frame {
        name: "main".to_string(),
        argc: 0,
        body: call,
        scope: indexmap! {},
    };
    let inc = Frame {
        name: "inc".to_string(),
        argc: 1,
        body: add,
        scope: indexmap! {
            "x".to_string() => Type::Integer,
            "y".to_string() => Type::Integer,
        },
    };
    let hello = Frame {
        name: "main".to_string(),
        argc: 0,
        body: IR::Call(
            Box::new(IR::Variable("printf".to_string())),
            vec![
                (IR::String("%g\\n".to_string()), Type::Integer),
                (IR::Float(3.45), Type::Float),
            ],
        ),
        scope: indexmap! {},
    };
    let asm = Assembly {
        extrn: vec!["printf".to_owned()],
        funcs: vec![main, inc],
    };
    println!("{}", asm.emit());
}
