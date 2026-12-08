let a = Box { value: 5.0 / 2.0 } in
let b = { value: 99, name: "mq" } in

let get_value(p) = p.value in

let _ = print(a |> get_value) in
print(b |> get_value)
