let "InitWindow" = None in "SetTargetFPS" = None in
let "ClearBackground" = None in "BeginDrawing" = None in
let "DrawText" = None in let "EndDrawing" = None in

let _ = r#InitWindow(500, 300, "raylib [core] example - basic window") in
let _ = r#SetTargetFPS(60)

let _ = r#BeginDrawing() in let _ = r#ClearBackground(4126537215) in
r#DrawText("Congrats! You created your first window!", 190, 200, 20, 0) in
r#EndDrawing()
