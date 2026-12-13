let _proto = List { car: Int, cdr: List } in
let link(x, y) = (
    if x.cdr == List
        then (let x.cdr = y in x)
        else link(x.cdr, y)
) in
let list(x) = List { car: x, cdr: List } in

let a = list(100) in
let b = link(a, list(200)) in

let _ = println(a.car) in
println(b.cdr.car)
