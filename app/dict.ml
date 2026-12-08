let a = Box { value: 10 } in
let b = { value: 99, name: "mq" } in

let get_value(p) = p.value in

let _ = print(a |> get_value) in
print(b |> get_value)
