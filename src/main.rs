pub mod emit;
pub use emit::*;
use indexmap::indexmap;
pub use indexmap::{IndexMap, IndexSet};

fn main() {
    let add = IR::Add(
        Type::Integer,
        Box::new(IR::Integer(1)),
        Box::new(IR::Integer(1)),
    );
    let main = Frame {
        name: "main".to_string(),
        argc: 0,
        body: add,
        scope: indexmap! {},
    };
    let asm = Assembly {
        extrn: vec![],
        funcs: vec![main],
    };
    println!("{}", asm.emit());
}
