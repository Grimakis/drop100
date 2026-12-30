    ; Two cells per byte, low nibble first. Advance after the high half.
    ADD A
    MOV E,A
    MVI D,0
    LXI H,shapes
    DAD D
    LXI D,test
    MVI B,4
check:
    MOV A,B
    ANI 1
    MOV A,M
    JZ nibble
    INX H
    RRC
    RRC
    RRC
    RRC
nibble:
    PUSH H
    MOV H,A
    ANI 3
    MOV C,A
    LDA tx
    ADD C
    CPI 12
    JC validx
    POP H
    STC
    RET
validx:
    MOV C,A
    MOV A,H
    RRC
    RRC
    ANI 3
    MOV H,A
    LDA ty
    ADD H
    POP H
