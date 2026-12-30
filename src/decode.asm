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
