.section .text,"ax"
.global extension_entry
extension_entry:
    pushal
    push %ebp
    push %ebx
    call extension_tick
    add $8,%esp
    popal
    /* Existing entry preserves registers and reconstructs native LEA. */
    jmp 0x194300
.section .note.GNU-stack,"",@progbits
