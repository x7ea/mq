let reduce(arr, func, idx) = (
    if idx + 1 < arr.len
        then func(arr[idx], reduce(arr, func, idx + 1))
        else arr[idx]
) in
let reduce(arr, func) = reduce(arr, func, 0) in

let add(n, m) = n + m in
let a = [1, 2, 3, 4, 5] in
reduce(a, add) |> println
