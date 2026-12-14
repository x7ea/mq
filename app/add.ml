let _ = Coordinate { x: Int, y: Int } in
let print(this) = (
    let _ = print("( ") in let _ = print(this.x) in
    let _ = print(", ") in let _ = print(this.y) in
    print(" )")
) in

let user = { name: "x7ea" } in

let object = (
    let "calloc" = (typeof user) + Coordinate in
    let size = (sizeof (typeof user)) + (sizeof Coordinate) in
    calloc(size, 8)
) in

let object.name = user.name + ".dev" in
let object.x = 5 in let object.y = 8 in
let _ = println(object.name) in println(object)
