let proto = List { car: 100, cdr: List } in
let car(x) = (let List = x in x.car) in
let cdr(x) = (let List = x in x.cdr) in

print(car(proto))
