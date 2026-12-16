let base = 512 in
let _addr(n) = (
    let offset = n * 8 in
    base + offset
) in
_addr(2) + base |> println
