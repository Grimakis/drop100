    ; Each rotation has four cells. Bits 0..1 hold x and 2..3 hold y.
    ADD A
    ADD A
    MOV E,A
    MVI D,0
    LXI H,shapes
    DAD D
    LXI D,test
    MVI B,4
check:
    MOV A,M
    ANI 3
    MOV C,A
    LDA tx
    ADD C
    CPI 12
    JNC blocked
    MOV C,A
    PUSH B
    MOV A,M
    RRC
    RRC
    ANI 3
    MOV C,A
    LDA ty
    ADD C
    POP B
