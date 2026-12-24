let "printf" = None in
let "calloc" = None in

let toInt(x) = (
    let "atoi" = Int in
    atoi(x :: Str)
) in
let toFloat(x) = (
    let "atof" = Float in
    atof(x :: Str)
) in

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
let print(arr) = (
    let _ = printf("[ ") in
    print(arr, 0)
) in

let println(x) = (
    let _ = print(x) in
    print("\n")
) in

let input() = (
    let "calloc" = Str in
    let "scanf" = None in
    let buf = calloc(512, 1) in
    (let _ = scanf("%[^\n]%*1[\n]", buf) in buf)
) in

let r#Eql(n, m) = (
    let "strcmp" = Int in
    strcmp(n :: Str, m :: Str) == 0
) in
let r#Add(n, m) = (
    let "strcat" = None in
    let "calloc" = typeof n in
        let size = sizeof(n :: Str) + sizeof(m :: Str) in
        let buffer = calloc(size + 1, 1) in
    let _ = strcat(buffer, n) in
    let _ = strcat(buffer, m) in
    buffer
) in
let sizeof(this) = (
    let "strlen" = Int in
    strlen(this :: Str)
) in

let clone(object) = (
    let "memcpy" = None in
    let "calloc" = typeof object in
        let size = (sizeof object) * 8 in
        let buffer = calloc(size, 1) in
    let _ = memcpy(buffer, object, size) in
    buffer
) in

let copy(dest, src, idx, base) = (
    if (sizeof dest) != base then (
        let dest[base] = src[idx] in
        copy(dest, src, idx + 1, base + 1)
    ) else dest
) in
let copy(dest, src, base) = copy(dest, src, 0, base) in
let r#Add(n, m) = (
    let elm = n[Int] :: (typeof m[Int]) in
    let buf = [typeof elm; (sizeof n) + (sizeof m)] in
    (let _ = copy(buf, n, 0) in copy(buf, m, sizeof n))
) in

let read(path) = (
    let "calloc" = Str in
    let "fopen" = File in let "fclose" = None in let "fread" = Int in
    let "fseek" = None in let "ftell" = Int in let "rewind" = None in

    let fp = fopen(path, "r") in
    let size = (let _ = fseek(fp, 0, 2) in ftell(fp)) in
    let _ = rewind(fp) in

    let buffer = calloc(size, 1) in
        let _ = fread(buffer, 1, size, fp) in
        let _ = fclose(fp) in
    buffer
) in

let write(path, content) = (
    let "fopen" = File in let "fclose" = None in let "fwrite" = Int in

    let fp = fopen(path :: Str, "w") in
    let _ = fwrite(
        content :: Str, 1, sizeof content, fp
    ) in
    fclose(fp)
) in
