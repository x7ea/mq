let a = Hoge { value: 5.0 / 2.0 } in
let b = { name: "Mq",  value: 99 } in

let getValue(this) = this.value in

let _ = print(a |> getValue) in
let _ = print(b |> getValue) in
print(b.name)
