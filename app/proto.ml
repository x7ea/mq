let _proto = List { car: T, cdr: List } in
let link(x, y) = (
    if x.cdr == List
        then (let x.cdr = y in x)
        else link(x.cdr, y)
) in

let a = List { car: "A", cdr: List } in
let b = List { car: 1, cdr: List } in
let _ = link(a,b) in

let _ = println(a.car) in
println(b.car)
