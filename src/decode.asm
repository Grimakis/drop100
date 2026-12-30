; Invoked by BASIC with A = destination page, HL = string descriptor.
; The stub itself resides in D%(). The loader patches the destination
; for each 192-character record. All branch operands are word-aligned.
    MOV C,A
    LXI D,0
    MOV B,M
    INX H
    MOV A,M
    INX H
    MOV H,M
    MOV L,A
    ; Accumulate two rolling byte sums over the encoded disk stream.
    PUSH D
    PUSH B
    PUSH H
    LXI D,0
sumloop:
    MOV A,E
    ADD M
    MOV E,A
    ADD D
    MOV D,A
    INX H
    DCR B
    .hex 0000
    JNZ sumloop
    XCHG
    SHLD sums
    POP H
    POP B
    POP D
    .hex 00
pair:
    MOV A,M
    INX H
    SUI 65
    CPI 16
    .hex 00
    JZ page
    RLC
    RLC
    RLC
    RLC
    .hex 00
    JMP low
page:
    MOV A,C
low:
    ADD M
    SUI 65
    STAX D
    INX D
    INX H
    DCR B
    DCR B
    JNZ pair
    RET
