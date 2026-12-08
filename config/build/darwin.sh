run() {
    cat ./lib/std.ml ./lib/core.ml  $1 > main.ml
    cargo run --quiet ./main.ml --abi ./config/abi/macOS.toml
    nasm -w-implicit-abs-deprecated -f macho64 --prefix _ -g -o main.o main.asm
    gcc main.o  -O3 -pthread -o main -Wl,-w -framework CoreFoundation
    codesign -s "Mq Compiler" -i "com.mq-lang.main" -f ./main
    ./main
}

for src; do
    run $src
done
