/* Steam 20356265: face_player pan block. EBX is script+69.
 * Separate named models retain native texture variants without shared skin edits.
 * Bit 128 is inverted: absent in old profiles means normal billboards (On).
 */
.intel_syntax noprefix
.code32
.global flora_rotation
flora_rotation:
    cmp DWORD PTR [ebx+0x26c10],0
    je block_end
    cmp DWORD PTR [ebx+0x27f4c],0
    jne block_end
    mov eax,DWORD PTR [ebx+0x2825c]
    mov esi,DWORD PTR [eax]
    push esi
    push DWORD PTR [ebx+0x2fa68]
    call DWORD PTR [ebx+0x29768]
    add esp,8
    mov eax,DWORD PTR [ebx+0x2fa68]
    mov edx,DWORD PTR [eax+12]
    push edx
    lea edi,[ebx+prefixes-69]
next_prefix:
    cmp BYTE PTR [edi],0
    je unrelated
    push edi
    push DWORD PTR [esp+4]
    call DWORD PTR [ebx+0x2955c]
    add esp,8
    test eax,eax
    jnz scenery
skip_prefix:
    cmp BYTE PTR [edi],0
    lea edi,[edi+1]
    jne skip_prefix
    jmp next_prefix
unrelated:
    pop edx
    jmp rotate
scenery:
    pop edx
    /* Copy basename, keeping its prefix for native type dispatch. */
    sub esp,36
    mov edi,esp
    mov ecx,28
copy_name:
    mov al,BYTE PTR [edx]
    inc edx
    stosb
    cmp al,'.'
    je extension
    test al,al
    loopne copy_name
    add esp,36
    jmp rotate
extension:
    dec edi
    xor ecx,ecx
    cmp BYTE PTR [edi-1],'@'
    sete cl
    test BYTE PTR [ebx+0x1966c0-69+20],128
    jz normal
    test ecx,ecx
    jnz unchanged
    mov BYTE PTR [edi],'@'
    inc edi
    jmp morph
normal:
    test ecx,ecx
    jz unchanged
    dec edi
morph:
    mov DWORD PTR [edi],0x6c646d2e /* .mdl */
    mov BYTE PTR [edi+4],0
    push esp
    push esi
    call DWORD PTR [ebx+0x26c60]
    add esp,8
    mov DWORD PTR [esi+28],0
unchanged:
    add esp,36
    test BYTE PTR [ebx+0x1966c0-69+20],128
    jnz block_end
rotate:
    mov eax,DWORD PTR [ebx+0x267c0]
    mov eax,DWORD PTR [eax]
    mov eax,DWORD PTR [eax+52]
    sub eax,180*1024
    mov DWORD PTR [esi+28],eax
    jmp block_end
.org 0x124,0x90
block_end:
.section .rodata
prefixes:
    .asciz "tree_00", "rock_00", "bush_00", "cactus_00", "grass_00"
    .asciz "atol_tree_", "atol_bush_", "jungle_tree_", "desert_tree", "corn_00", "tree$00", "grass$00"
    .byte 0
