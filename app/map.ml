let map(arr, func, idx) = (
    if arr.len != idx then (
        let arr[idx] = func(arr[idx]) in
        map(arr, func, idx + 1)
    ) else arr
) in
let map(arr, func) = map(arr, func, 0) in

let dup(n) = n * 2.5 in
let a = [1.0, 2.0, 3.0, 4.0, 5.0] in
let a[let a = 0.1 in 0] = (let a = dup(1.2) in 10.0) in
a |> println
