let content = read("README.md") in
let _ = content |> println in
write("file.txt", content)
