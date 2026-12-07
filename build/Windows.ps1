Import-Module "C:\Program Files\Microsoft Visual Studio\2022\Community\Common7\Tools\Microsoft.VisualStudio.DevShell.dll"
Enter-VsDevShell -VsInstallPath "C:\Program Files\Microsoft Visual Studio\2022\Community" -SkipAutomaticLocation -DevCmdArguments "-arch=x64"

function Run-Mq {
    Get-Content ./lib/std.ml, ./lib/user32.ml, $args[0] | Set-Content main.ml
    cargo run --quiet ./main.ml --abi ./config/Windows.toml
    nasm -w-implicit-abs-deprecated -f win64 -g -o main.obj main.asm
    cl main.obj -O3 -o main.exe -luser32 "-Wl,--image-base,0x400000" "-Wl,--disable-high-entropy-va"
    .\main.exe
}

foreach ($src in Get-Item -Path $args[0]) {
    Run-Mq  $src
}
