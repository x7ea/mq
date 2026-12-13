let reduce(this, idx) = (
    if idx + 1 < this.obj.len then (
        let next = reduce(this, idx + 1) in
        this.callback(next, this.obj[idx])
    ) else this.obj[idx]
) in
let reduce(array, func) = reduce({ obj: array, callback: func }, 0) in

let add(n, m) = n + m in
let a = [1, 2, 3, 4, 5] in
reduce(a, add) |> println
