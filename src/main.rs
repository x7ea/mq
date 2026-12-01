pub mod emit;
pub use emit::*;
use indexmap::indexmap;
pub use indexmap::{IndexMap, IndexSet};

fn main() {
    let x = Box::new(IR::Variable("x".to_string()));
    let add = IR::Add(Type::Integer, Box::new(IR::Integer(1)), x);
    let main = Frame {
        name: "main".to_string(),
        argc: 0,
        body: add,
        scope: indexmap! { "x".to_string() => Type::Integer },
    };
    let asm = Assembly {
        extrn: vec![],
        funcs: vec![main],
    };
    println!("{}", asm.emit());
}
