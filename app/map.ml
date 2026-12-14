let map(this, idx) = (
    if (sizeof this.obj) != idx then (
        let this.obj[idx] =
            this.callback(this.obj[idx]) in map(this, idx + 1)
    ) else this.obj
) in
let map(array, func) = map({ obj: array, callback: func }, 0) in

let dup(n) = n * 2 in
let a = [1, 2, 3] + [4, 5] in
[clone(a), map(a, dup)] |> println
