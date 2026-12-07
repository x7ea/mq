cat ./lib/std.ml ./lib/gtk.ml $1 > main.ml
cargo run --quiet ./main.ml --abi ./config/macOS.toml
nasm -w-implicit-abs-deprecated -f macho64 --prefix _ -g -o main.o main.asm
gcc main.o  -O3 -pthread -o main
codesign -s - -f ./main
./main
