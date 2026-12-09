let add(a, b, c, d, e, f, g, h, i, j) = a + b + c + d + e + f + g + h + i + j in

let _ = add(1, 2, 3, 4, 5, 6, 7, 8, 9, 10) |> print in
let _ = add(0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 1.0) |> print

let add(n, m) = n + m in
let plus(i) = add(i, 0.1) in
let plus(i) = add(i, 1) in

let x = 4.3 in
let Float = x in
let _ = print(x) in

let x = 5 in
let _ = (
    let x = 3.14 in
    let z = plus(x) in
    print(z)
) in
let y = plus(x) in
print(y)
