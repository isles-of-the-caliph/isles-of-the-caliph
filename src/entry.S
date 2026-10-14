.section .text,"ax"
.global entry
entry:
    pushal
    push %ebp
    push %ebx
    call controller
    add $8,%esp
    popal
    lea 0x38f18(%ebx),%eax
    ret
.section .note.GNU-stack,"",@progbits
.section .text,"ax"
.macro binding name, kind
.global bind_\name
bind_\name:
    push 4(%esp)
    call *0x27de4(%ebx)
    add $4,%esp
    push $\kind
    push %eax
    push %ebx
    call rebind
    add $12,%esp
    ret
.endm
binding attack, 0
binding block, 1
binding up, 2
binding down, 3
binding left, 4
binding right, 5

binding enter, 6
binding escape, 7

.global interaction_trace_entry
interaction_trace_entry:
    push 0(%ebp)
    push 16(%esp)
    push 16(%esp)
    push 16(%esp)
    push %ebx
    call use_trace
    add $20,%esp
    ret

/* hitcheck stores the attacker's adjusted yaw at frame+0x18. Keep the
 * native 18-unit reach and damage dispatch, but support every facing angle. */
.global combat_trace_entry
combat_trace_entry:
    push 0x18(%ebp)
    push 16(%esp)
    push 16(%esp)
    push 16(%esp)
    push %ebx
    call interaction_trace
    add $20,%esp
    ret

/* spider_event is the shared monster AI. Frame+20/+24 hold abs XY deltas.
 * This only replaces the narrow row/column gate preceding native LOS. */
.global enemy_range_entry
enemy_range_entry:
    push 0x24(%ebp)
    push 0x20(%ebp)
    call enemy_melee_range
    add $8,%esp
    ret
