compile() {
    cat ./lib/std.n5 ./lib/gtk.n5 $1 > main.n5
    cargo run --quiet ./main.n5 --abi ./config/Linux.toml

    nasm -w-implicit-abs-deprecated -f elf64 -g -F dwarf -o main.o main.asm
    gcc main.o $(pkg-config --cflags --libs gtk+-3.0) -no-pie -z noexecstack -O3 -rdynamic -pthread -o main
}

for src; do
    compile $src && ./main
done
