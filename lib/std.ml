let "printf" = None in
let "calloc" = Str in
let "scanf" = None in
let "atoi" = Int in

let print(x) = (let Str = x in printf("%s\n", x)) in
let print(x) = (let Int = x in printf("%ld\n", x)) in
let print(x) = (let Float = x in printf("%g\n", x)) in
let print(x) = (printf("%s\n", if x then "true" else "false")) in

let input() = (
    let buf = calloc(512, 1) in
    let _ = scanf("%[^\n]%*1[\n]", buf) in
    buf
) in
