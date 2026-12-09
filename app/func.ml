let compose(f, g, x) = f(g(x)) in
let inc(n) = n + 1 in
let dup(n) = n * 2 in

let x = compose(inc, dup, 2) in
println(x)
