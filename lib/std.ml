let "printf" = None in
let "calloc" = Str in

let toInt(x) = (let Str = x in let "atoi" = Int in atoi(x)) in
let toFloat(x) = (let Str = x in let "atof" = Float in atof(x)) in

let print(x) = (let Str = x in printf("%s", x)) in
let print(x) = (let Int = x in printf("%ld", x)) in
let print(x) = (let Float = x in printf("%g", x)) in
let print(x) = (print(if x then "true" else "false")) in

let print(arr, idx) = (
    if arr.len != idx then (
        let _ = print(arr[idx]) in
        let _ = print(", ") in
        print(arr, idx + 1)
    ) else print("]")
) in
let print(arr) = (
    let _ = printf("[ ") in
    print(arr, 0)
) in

let println(x) = (let _ = print(x) in print("\n")) in

let input() = (
    let "scanf" = None in
    let buf = calloc(512, 1) in
    let _ = scanf("%[^\n]%*1[\n]", buf) in
    buf
) in

let len(this) = (
    let Str = this in
    let "strlen" = Int in strlen(this)
) in

let r#Add(n, m) = (
    let "strcat" = None in
    let buf = calloc(len(n) + len(m), 1) in
    let _ = strcat(buf, n) in
    let _ = strcat(buf, m) in
    buf
) in
