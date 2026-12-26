let a = Hoge { value: 5.0 / 2.0 } in
let b = { head: { name: "Mq" }, value: 9 } in

let getValue(this) = this.value in

let _ = println(a |> getValue) in
let _ = println(b |> getValue) in
let b.head.name = b.head.name + "2" in
println(b.head.name)
