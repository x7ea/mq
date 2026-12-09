let map(arr, func, idx) = (
    if arr.len != idx
        then (let arr[idx] = func(arr[idx]) in map(arr, func, idx + 1))
        else arr
) in
let map(arr, func) = map(arr, func, 0) in

let dup(n) = n * 2 in

let a = [1, 2, 3, 4, 5] in
let a = map(a, dup) in
println(a)
