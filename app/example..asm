section .data
	Str.L0 db "x = %g", 10, 0
	Float.L1 dq 0.1
	Str.L2 db "x = %ld", 10, 0
	Float.L3 dq 4.3
	Float.L4 dq 3.14

section .text
	global main
	extern printf

print_Float:
	push rbp
	mov rbp, rsp
	sub rsp, 16
	movsd [rbp-8], xmm0
	movsd xmm0, [rbp-8]
	sub rsp, 8
	movsd [rsp], xmm0
	mov rax, Str.L0
	push rax
	pop rdi
	movsd xmm0, [rsp]
	add rsp, 8
	lea rax, [printf]
	mov r10, rax
	mov rax, 1
	call r10
	leave
	ret

add_Float_Float:
	push rbp
	mov rbp, rsp
	sub rsp, 16
	movsd [rbp-8], xmm0
	movsd [rbp-16], xmm1
	movsd xmm0, [rbp-8]
	sub rsp, 8
	movsd [rsp], xmm0
	movsd xmm0, [rbp-16]
	movsd xmm1, xmm0
	movsd xmm0, [rsp]
	add rsp, 8
	addsd xmm0, xmm1
	leave
	ret

plus_Float:
	push rbp
	mov rbp, rsp
	sub rsp, 16
	movsd [rbp-8], xmm0
	movsd xmm0, [Float.L1]
	sub rsp, 8
	movsd [rsp], xmm0
	movsd xmm0, [rbp-8]
	sub rsp, 8
	movsd [rsp], xmm0
	movsd xmm0, [rsp]
	add rsp, 8
	movsd xmm1, [rsp]
	add rsp, 8
	lea rax, [add_Float_Float]
	mov r10, rax
	mov rax, 2
	call r10
	leave
	ret

add_Integer_Integer:
	push rbp
	mov rbp, rsp
	sub rsp, 16
	mov [rbp-8], rdi
	mov [rbp-16], rsi
	mov rax, [rbp-8]
	push rax
	mov rax, [rbp-16]
	mov r10, rax
	pop rax
	add rax, r10
	leave
	ret

plus_Integer:
	push rbp
	mov rbp, rsp
	sub rsp, 16
	mov [rbp-8], rdi
	mov rax, 1
	push rax
	mov rax, [rbp-8]
	push rax
	pop rdi
	pop rsi
	lea rax, [add_Integer_Integer]
	mov r10, rax
	xor rax, rax
	call r10
	leave
	ret

print_Integer:
	push rbp
	mov rbp, rsp
	sub rsp, 16
	mov [rbp-8], rdi
	mov rax, [rbp-8]
	push rax
	mov rax, Str.L2
	push rax
	pop rdi
	pop rsi
	lea rax, [printf]
	mov r10, rax
	xor rax, rax
	call r10
	leave
	ret

main:
	push rbp
	mov rbp, rsp
	sub rsp, 48
	movsd xmm0, [Float.L3]
	movsd [rbp-8], xmm0
	movsd xmm0, [rbp-8]
	sub rsp, 8
	movsd [rsp], xmm0
	movsd xmm0, [rsp]
	add rsp, 8
	lea rax, [print_Float]
	mov r10, rax
	mov rax, 1
	call r10
	mov [rbp-16], rax
	mov rax, 5
	mov [rbp-24], rax
	movsd xmm0, [Float.L4]
	movsd [rbp-32], xmm0
	movsd xmm0, [rbp-32]
	sub rsp, 8
	movsd [rsp], xmm0
	movsd xmm0, [rsp]
	add rsp, 8
	lea rax, [plus_Float]
	mov r10, rax
	mov rax, 1
	call r10
	sub rsp, 8
	movsd [rsp], xmm0
	movsd xmm0, [rsp]
	add rsp, 8
	lea rax, [print_Float]
	mov r10, rax
	mov rax, 1
	call r10
	mov [rbp-40], rax
	mov rax, [rbp-24]
	push rax
	pop rdi
	lea rax, [plus_Integer]
	mov r10, rax
	xor rax, rax
	call r10
	mov [rbp-48], rax
	mov rax, [rbp-48]
	push rax
	pop rdi
	lea rax, [print_Integer]
	mov r10, rax
	xor rax, rax
	call r10
	leave
	ret

