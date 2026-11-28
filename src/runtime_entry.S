.section .text,"ax"
.global extension_entry
extension_entry:
    pushal
    push %ebp
    push %ebx
    call extension_tick
    add $8,%esp
    popal
    cmpl $0,0x1966c0-0x45+4(%ebx)
    je 1f
    lea 0x38f18(%ebx),%eax
    ret
1:  jmp 0x194300
.global native_move_gate
native_move_gate:
    cmpl $0x49534c32,0x1966c0-0x45(%ebx)
    jne 2f
    cmpl $0,0x1966c0-0x45+4(%ebx)
    je 2f
    testl $1,0x1966c0-0x45+20(%ebx)
    jnz 2f
    cmpl $0,0x1966c0-0x45+28(%ebx)
    je 2f
    jmp *0x1966c0-0x45+28(%ebx)
2:  ret
.section .note.GNU-stack,"",@progbits
.section .text,"ax"
.macro event name, kind
.global event_\name
event_\name:
    pushal
    push $\kind
    push %ebp
    push %ebx
    call runtime_event
    add $12,%esp
    popal
.endm
event load, 1
    ret
event new, 2
    mov 0x33bec(%ebx),%eax
    ret
event save, 3
    mov 0x29f84(%ebx),%eax
    ret
/* Resource reads expose unlimited values only while the current profile's
 * completion-gated god mode is active. Native stored values remain intact. */
.macro resource_read name, offset, reg, value
.global read_\name
read_\name:
    pushf
    cmpl $0,0x1966c0-0x45+44(%ebx)
    je 1f
    .if \offset == 0x2869c
    mov 0x27ff0(%ebx),%\reg
    .else
    mov $\value,%\reg
    .endif
    jmp 2f
1:  mov \offset(%ebx),%\reg
2:  popf
    ret
.endm
resource_read health_eax,0x28680,eax,102400
resource_read health_ecx,0x28680,ecx,102400
resource_read health_edx,0x28680,edx,102400
resource_read stamina_eax,0x2869c,eax,102400
resource_read stamina_ecx,0x2869c,ecx,102400
resource_read stamina_edx,0x2869c,edx,102400
resource_read silver_eax,0x28698,eax,2147482624
resource_read silver_ecx,0x28698,ecx,2147482624
resource_read silver_edx,0x28698,edx,2147482624
.macro resource_write name, offset
.global write_\name
write_\name:
    pushf
    cmpl $0,0x1966c0-0x45+44(%ebx)
    jne 1f
    mov %eax,\offset(%ebx)
1:  popf
    ret
.endm
resource_write health,0x28680
resource_write stamina,0x2869c
resource_write silver,0x28698
.global native_speed
native_speed:
    pushf
    mov 0x267f0(%ebx),%eax
    cmpl $0,0x1966c0-0x45+40(%ebx)
    je 1f
    sar $1,%eax
1:  popf
    ret

event ending, 4
    mov 0x26a74(%ebx),%eax
    ret

event load_begin, 6
    mov 0(%ebp),%eax
    ret
/* Preserve the original XP call's arguments and return value. */
event defeat, 7
    jmp 0x4a7b9

.macro options name, kind
.global options_\name
options_\name:
    pushal
    push $\kind
    push %ebx
    call runtime_options
    add $8,%esp
    popal
    ret
.endm
options apply,8
options labels,9
.global options_updates
options_updates:
    call options_labels
    /* The pending native copy clears old_update_2 with an ANSI literal.
     * str_cpy ORs the source Unicode bit, but never clears the old one. */
    mov 4(%esp),%eax
    andl $-65,20(%eax)
    mov 0x29564(%ebx),%eax
    ret

/* Called in place of mov str_cpy,eax / call eax, with unchanged C arguments.
 * Native str_cpy will set bit 0x40 when the source is a Unicode STRING. */
.global message_copy
message_copy:
    mov 4(%esp),%eax
    cmp 8(%esp),%eax
    je 1f
    andl $-65,20(%eax)
1:  jmp *0x29564(%ebx)

/* collision_checker: gate interaction hits before native side effects.
 * c_trace uses 22.10 units: doors keep 4.5 units, other targets use 8.
 * Patched call at 0x13fa33 returns at 0x13fa38. Out-of-range hits return zero
 * through the native epilogue at 0x14615b, before any interaction side effects. */
.global interaction_reach
interaction_reach:
    pushf
    push %ecx
    cmpl $4608,%eax
    jle 1f
    mov 0x27368(%ebx),%ecx
    mov (%ecx),%ecx
    test %ecx,%ecx
    jz 1f
    mov 84(%ecx),%ecx
    test %ecx,%ecx
    jz 1f
    cmpl $2048,148(%ecx)
    je 2f
    cmpl $8192,%eax
    jle 1f
2:  mov $0,%eax
    addl $0x6723,8(%esp)
1:  pop %ecx
    popf
    mov %eax,0x160(%ebp)
    ret

/* Only the player collision_checker switch call is gated; script-driven switches
 * retain their original behavior. Preserve native fallback if the module failed. */
.global lever_approach
lever_approach:
    cmpl $0,0x1966c0-0x45+4(%ebx)
    jne event_lever
    jmp *0x650(%ebx)
event lever, 10
    ret
