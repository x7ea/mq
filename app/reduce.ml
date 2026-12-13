let reduce(array, func, index) = (
    if index + 1 < array.len then (
        let next = reduce(array, func, index + 1) in
        func(next, array[index])
    ) else array[index]
) in
let reduce(array, func) = reduce(array, func, 0) in

let add(n, m) = n * m in
let a = [1, 2, 3, 4, 5] in
reduce(a, add) |> println
