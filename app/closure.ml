let base = 5 in
let _add(n) = (
    let base = base + n in base
) in
_add(2) + base |> println
