let proto = List { car: 100, cdr: List } in
let car(x) = (let List = x in x.car) in
let cdr(x) = (let List = x in x.cdr) in

let proto.cdr = List { car: 200, cdr: List } in
let proto.cdr.cdr = List { car: 300, cdr: List } in
print(proto.cdr.cdr.car)
