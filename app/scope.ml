let add(n, m) = n + m in
let plus(i) = add(i, 0.1) in
let plus(i) = add(i, 1) in

let x = 4.3 in
let Float = x in
let _ = println(x) in

let x = 5 in
let _ = (
    let x = 3.14 in
    let z = plus(x) in
    println(z)
) in
let y = plus(x) in
println(y)
