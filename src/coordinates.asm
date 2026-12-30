    ADD A
    ADD A
    ADD A
    MOV E,A
    MVI D,0
    LXI H,shapes
    DAD D
    LXI D,test
    MVI B,4
check:
    LDA tx
    ADD M
    CPI 12
    JNC blocked
    MOV C,A
    INX H
    LDA ty
    ADD M
