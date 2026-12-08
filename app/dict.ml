let a = Box { value: 5.0 / 2.0 } in
let b = { name: "mq",  value: 99 } in

let get_value(p) = p.value in

let _ = print(a |> get_value) in
print(b |> get_value)
