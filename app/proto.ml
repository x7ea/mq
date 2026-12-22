let _proto = List { car: Str, cdr: List } in
let link(x, y) = (
    if x.cdr == List
        then (let x.cdr = y in x)
        else link(x.cdr, y)
) in
let list(x) = List { car: x, cdr: List } in

let a = list("Anarchist") in
let b = list("Bolshevik") in
let _ = link(a, b) in

println(a.car + a.cdr.car)
