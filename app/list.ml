let proto = List { car: "AA", cdr: List } in
let car(x) = (let List = x in x.car) in
let cdr(x) = (let List = x in x.cdr) in

let proto.cdr = List { car: 200, cdr: List } in
let _ = print(proto.car) in
let a = cdr(proto) in
print(a.car)
