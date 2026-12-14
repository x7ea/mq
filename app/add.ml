let user = { name: "x7ea" } in
let _ = Coordinate { x: Int, y: Int } in

let object = (
    let "calloc" = (typeof user) + Coordinate in
    calloc(3, 8)
) in
println(object.name)
