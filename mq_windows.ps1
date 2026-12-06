Get-Content ./lib/std.ml, ./lib/win.ml, $args[0] | Set-Content main.ml
cargo run --quiet ./main.ml --abi ./config/Windows.toml
nasm -w-implicit-abs-deprecated -f win64 -g -o main.obj main.asm
x86_64-w64-mingw32-gcc main.obj -O3 -o main.exe -luser32 -Wl,--image-base,0x400000 -Wl,--disable-high-entropy-va
.\main.exe
