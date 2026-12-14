let a = { x: 5 } in
let b = { y: 1.2 } in

let c = (let alloc = [(typeof a) + (typeof b); 1] in alloc[0]) in
let c = c.y in
println(c)
