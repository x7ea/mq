run_windows() {
    cat ./lib/std.ml $1 > main.ml
    cargo run --quiet ./main.ml --abi ./config/Windows.toml
    nasm -w-implicit-abs-deprecated -f win64 -g -o main.obj main.asm
    x86_64-w64-mingw32-gcc main.obj -O3 -o main.exe -Wl,--image-base,0x400000 -Wl,--disable-high-entropy-va
    VK_ICD_FILENAMES=/dev/null wine ./main.exe
}

run_linux() {
    cat ./lib/std.ml ./lib/gtk.ml $1 > main.ml
    cargo run --quiet ./main.ml --abi ./config/Linux.toml
    nasm -w-implicit-abs-deprecated -f elf64 -g -F dwarf -o main.o main.asm
    gcc main.o $(pkg-config --cflags --libs gtk+-3.0) -no-pie -z noexecstack -O3 -rdynamic -pthread -o main
    ./main
}

for src; do
    run_windows $src
done
