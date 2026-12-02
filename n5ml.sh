n5ml $1 --abi ./config/Linux.toml
nasm -w-implicit-abs-deprecated -f elf64 -g -F dwarf -o "${1%.*}.o" "${1%.*}.asm"
gcc "${1%.*}.o" -no-pie -z noexecstack -O3 -rdynamic -pthread -o "${1%.*}"
./"${1%.*}"
echo $?
rm "${1%.*}" "${1%.*}.asm" "${1%.*}.o"
