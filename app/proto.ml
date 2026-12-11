let _proto = List { car: Int, cdr: List } in
let car(x) = (let List = x in x.car) in
let cdr(x) = (let List = x in x.cdr) in

let link(x, y) = (
    let List = x in let List = y in
    if x.cdr == List
        then (let x.cdr = y in x)
        else link(x.cdr, y)
) in
let list(x) = List { car: x, cdr: List } in

let a = list(100) in
let b = link(list(200), list(300)) in

let _ = println(a |> car) in
println(b |> cdr |> car)
