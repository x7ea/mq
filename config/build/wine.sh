run() {
    cat ./lib/std.ml ./lib/user32.ml $1 > main.ml
    cargo run --quiet ./main.ml --abi ./config/abi/Windows.toml
    nasm -w-implicit-abs-deprecated -f win64 -g -o main.obj main.asm
    x86_64-w64-mingw32-gcc main.obj -O3 -o main.exe -Wl,--image-base,0x400000 -Wl,--disable-high-entropy-va
    VK_ICD_FILENAMES=/dev/null wine ./main.exe
}

for src; do
    run $src
done
