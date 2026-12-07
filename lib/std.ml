let toInt(x) = (
    let Str = x in
    let "atoi" = Int in
    atoi x
) in

let toFloat(x) = (
    let Str = x in
    let "atof" = Float in
    atof x
) in

let print(x) = (
    let "printf" = None in
    let Str = x in printf("%s\n", x)
) in
let print(x) = (
    let "printf" = None in
    let Int = x in printf("%ld\n", x)
) in
let print(x) = (
    let "printf" = None in
    let Float = x in printf("%g\n", x)
) in
let print(x) = (
    let "printf" = None in
    printf("%s\n", if x then "true" else "false")
) in

let input() = (
    let "calloc" = Str in
    let "scanf" = None in
    let buf = calloc(512, 1) in
    let _ = scanf("%[^\n]%*1[\n]", buf) in
    buf
) in
