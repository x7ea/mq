let fact(n) = (
    if n > 0 then
        fact(n - 1) * n
        else 1
) in

let n = (toInt input()) in
print fact(n)
