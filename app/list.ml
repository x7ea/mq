let proto = List { car: 100, cdr: List } in
let car(x) = (let List = x in x.car) in
let cdr(x) = (let List = x in x.cdr) in

let link(x, y) = (
    let List = x in let List = y in
    if x.cdr == List
        then (let x.cdr = y)
        else link(x.cdr)
)

let _ = print(proto |> car) in
let proto.cdr = List { car: 200, cdr: List } in
print(proto |> cdr |> car)
