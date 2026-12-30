; First quoted literal at program + 8. BASIC passes D(0)'s address
; in HL. No writes to the program. Offsets are fixed by the generator.
; Each loop uses HL for its own entry address and the stack top for
; the input cursor. XTHL swaps them. PUSH H / RNZ branches back when
; B is nonzero. C accumulates all mismatches across both hook ranges.
    PUSH H
    LHLD 0xf67c
    LXI D,payload
    DAD D
    INR H
    XRA A
    MOV C,A
    PUSH H
    LHLD 0xf67c
    LXI D,vec
    DAD D
    INR H
    LXI D,0xf5f6
    MVI B,15
vec:
    XTHL
    XCHG
    MOV A,M
    XCHG
    ADI bias
    .hex ae  ; XRA M
    ORA C
    MOV C,A
    INX H
    INX D
    DCR B
    XTHL
    PUSH H
    RNZ
    POP H
    LHLD 0xf67c
    LXI D,hook
    DAD D
    INR H
    LXI D,0xfada
    MVI B,96
hook:
    XTHL
    XCHG
    MOV A,M
    XCHG
    ADI bias
    .hex ae  ; XRA M
    ORA C
    MOV C,A
    INX H
    INX D
    DCR B
    XTHL
    PUSH H
    RNZ
    POP H
    POP H
    POP D
    MOV A,C
    ORA A
    RNZ
    PUSH D
    PUSH H
    LHLD 0xf67c
    LXI B,copyloop
    DAD B
    INR H
    MVI B,length
copyloop:
    XTHL
    MOV A,M
    SUI bias
    STAX D
    INX H
    INX D
    DCR B
    XTHL
    PUSH H
    RNZ
    POP H
    POP H
    POP D
    PUSH H
    LHLD 0xf67c
    LXI B,fix
    DAD B
    INR H
    MVI B,count
; Add the D array base to each word named in the trailing offset list.
fix:
    XTHL
    MOV A,M
    SUI bias
    INX H
    PUSH H
    MOV L,A
    XRA A
    MOV H,A
    DAD D
    MOV A,M
    ADD E
    MOV M,A
    INX H
    MOV A,D
    .hex 8e  ; ADC M
    MOV M,A
    POP H
    DCR B
    XTHL
    PUSH H
    RNZ
    POP H
    POP H
    RET
