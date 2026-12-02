cargo install --path . --quiet
n5ml $1 --abi ./config/Linux.toml
nasm -w-implicit-abs-deprecated -f elf64 -g -F dwarf -o main.o main.asm
gcc main.o -no-pie -z noexecstack -O3 -rdynamic -pthread -o main
./main
