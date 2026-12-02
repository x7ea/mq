compile() {
    cat ./lib/std.n5 ./lib/gtk.n5 $1 > main.n5
    RUST_LOG=info n5ml ./main.n5 --abi ./config/Linux.toml 2> compile.log

    nasm -w-implicit-abs-deprecated -f elf64 -g -F dwarf -o main.o main.asm
    gcc main.o $(pkg-config --cflags --libs gtk+-3.0) -no-pie -z noexecstack -O3 -rdynamic -pthread -o main

    ./main
}

for src; do
    compile $src
done
