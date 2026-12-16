let reduce(this, callback, idx) = (
    if idx + 1 < (sizeof this) then (
        let next = reduce(this, callback, idx + 1) in
        callback(this[idx], next)
    ) else this[idx]
) in
let reduce(this, callback) = reduce(this, callback, 0) in

let add(n, m) = n + m in
let x = [1, 2, 3]  + [4, 5] in
reduce(x, add) |> println
