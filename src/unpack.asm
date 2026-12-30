; Copy the decoder from the second literal into D and relocate its operands.
; The checked menu overlay performs the exact hook comparison before SCREEN.
    PUSH H
    LHLD 0xf67c
    LXI D,payload
    DAD D
    INR H
    POP D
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
