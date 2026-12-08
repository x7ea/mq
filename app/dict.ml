let a = Box { value: 5.0 / 2.0 } in
let b = { name: "mq",  value: 99 } in

let getValue(this) = this.value in

let _ = print(a |> getValue) in
print(b |> getValue)
