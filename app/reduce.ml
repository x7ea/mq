let reduce(this, idx) = (
    if idx + 1 < (sizeof this.obj) then (
        let next = reduce(this, idx + 1) in
        this.callback(next, this.obj[idx])
    ) else this.obj[idx]
) in
let reduce(iter, func) = reduce({ obj: iter, callback: func }, 0) in

let add(n, m) = n + m in
let x = [1, 2, 3] + [4, 5] in
reduce(x, add) |> println
