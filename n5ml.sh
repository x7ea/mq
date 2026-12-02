compile() {
    cat ./lib/std.n5 $1 > main.n5
    n5ml ./main.n5 --abi ./config/Linux.toml

    nasm -w-implicit-abs-deprecated -f elf64 -g -F dwarf -o main.o main.asm
    gcc main.o -no-pie -z noexecstack -O3 -rdynamic -pthread -o main

    ./main
}

for src; do
    compile $src
done
