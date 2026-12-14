let map(this, callback, idx) = (
    if (sizeof this) != idx then (
        let this[idx] = callback(this[idx]) in
        map(this, callback, idx + 1)
    ) else this
) in
let map(this, callback) = map(this, callback, 0) in

let dup(n) = n * 2 in
let x = [1, 2, 3, 4, 5] in
[clone(x), map(x, dup)] |> println
