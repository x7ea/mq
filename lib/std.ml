let "printf" = None in
let "calloc" = None in

let toInt(x) = (let "atoi" = Int in atoi(x :: Str)) in
let toFloat(x) = (let "atof" = Float in atof(x :: Str)) in

let print(x) = (printf("%s", x :: Str)) in
let print(x) = (printf("%d", x :: Int)) in
let print(x) = (printf("%g", x :: Float)) in
let print(x) = (print(if x then "true" else "false")) in

let print(arr, idx) = (
    if (sizeof arr) != idx then (
        let _ = print(arr[idx]) in let _ = print(", ") in
        print(arr, idx + 1)
    ) else print("]")
) in
let print(arr) = (let _ = printf("[ ") in print(arr, 0)) in
let println(x) = (let _ = print(x) in print("\n")) in

let input() = (
    let "calloc" = Str in let "scanf" = None in
    let buf = calloc(512, 1) in
    let _ = scanf("%[^\n]%*1[\n]", buf) in buf
) in

let r#Eql(n, m) = (let "strcmp" = Int in strcmp(n :: Str, m :: Str) == 0) in
let r#Add(n, m) = (
    let "strcat" = None in let "calloc" = typeof n in
    let buf = calloc(sizeof(n :: Str) + sizeof(m :: Str) + 1, 1) in
    let _ = strcat(buf, n) in let _ = strcat(buf, m) in buf
) in
let sizeof(this) = (let "strlen" = Int in strlen(this :: Str)) in

let clone(obj) = (
    let "memcpy" = None in
    let "calloc" = typeof obj in
    let buf = calloc(sizeof obj, 8) in
    let _ = memcpy(buf, obj, 8 * (sizeof obj)) in
    buf
) in

let copy(dest, src, idx, base) = (
    if (sizeof dest) != base then (
        let dest[base] = src[idx] in
        copy(dest, src, idx + 1, base + 1)
    ) else dest
) in
let r#Add(n, m) = (
    let check = n[Int] :: (typeof m[Int]) in
    let buf = [typeof check; (sizeof n) + (sizeof m)] in
    let _ = copy(buf, n, 0, 0) in copy(buf, m, 0, sizeof n)
) in
