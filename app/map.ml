let map(arr, func, idx) = (
    if arr.len != idx then (
        let arr[idx] = func(arr[idx]) in
        map(arr, func, idx + 1)
    ) else arr
) in
let map(arr, func) = map(arr, func, 0) in

let dup(n) = n * 2.5 in
let a = [1., 2., 3., 4., 5.] in
let a[let a = 0.1 in 0] = 5.0 in
map(a, dup) |> println
