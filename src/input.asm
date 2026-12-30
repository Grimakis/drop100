; Poll once per ROM tick, including during waits in the display driver.
; F92F counts 125..1 at the normal RTC interrupt rate. No vector changes.
poll:
    PUSH B
    LDA 0xf92f
    MOV B,A
    LDA phase
    SUB B
    JZ polldone
    JNC elapsed
    ADI 125
elapsed:
    MOV C,A
    MOV A,B
    STA phase
    PUSH H
    LXI H,gravity
    CALL subtract
    LXI H,repeat
    CALL subtract
    LXI H,soft
    CALL subtract
    POP H
    ; Keep the ROM keyboard queue from feeding commands to BASIC.
    DI
    XRA A
    STA 0xffaa
    IN 0xb9
    MOV B,A
    ; PA1 returns A, S, D in bits 0..2. Preserve the game action masks.
    PUSH D
    MVI A,253
    OUT 0xb9
    IN 0xe8
    CMA
    MOV D,A
    ANI 1
    RLC
    RLC
    RLC
    RLC
    MOV C,A
    MOV A,D
    ANI 4
    RLC
    RLC
    RLC
    ORA C
    MOV C,A
    MOV A,D
    ANI 2
    RRC
    RRC
    ORA C
    MOV C,A
    POP D
    ; W on PA2 bit 1
    MVI A,251
    OUT 0xb9
    IN 0xe8
    CMA
    ANI 2
    RRC
    RRC
    RRC
    ORA C
    MOV C,A
    MVI A,254
    OUT 0xb9
    IN 0xe8
    CMA
    ANI 3
    ORA C
    MOV C,A
    MVI A,191
    OUT 0xb9
    IN 0xe8
    CMA
    ANI 1
    RLC
    RLC
    ORA C
    MOV C,A
    MVI A,247
    OUT 0xb9
    IN 0xe8
    CMA
    ANI 2
    RLC
    RLC
    ORA C
    MOV C,A
    MOV A,B
    OUT 0xb9
    EI
    ; bits 0..7 Z X Space P A D W S
    LDA held
    CMA
    ANA C
    MOV B,A
    MOV A,C
    STA held
    LDA edge
    ORA B
    STA edge
    DI
    IN 0xb9
    MOV B,A
    MVI A,251
    OUT 0xb9
    IN 0xe8
    CMA
    ANI 33
    MOV C,A
    MVI A,254
    OUT 0xb9
    IN 0xe8
    CMA
    ; M and N share PA0 bits 6 and 5.
    PUSH D
    MOV D,A
    ANI 64
    RLC
    RLC
    RLC
    ORA C
    MOV C,A
    MOV A,D
    POP D
    ANI 32
    RLC
    ORA C
    MOV C,A
    MOV A,B
    OUT 0xb9
    EI
    ; bits 0,1,5,6 Q M Y N
    LDA aux
    CMA
    ANA C
    MOV B,A
    MOV A,C
    STA aux
    LDA extra
    ORA B
    STA extra
polldone:
    POP B
    RET
subtract:
    MOV A,M
    SUB C
    JNC storetime
    XRA A
storetime:
    MOV M,A
    RET

; Bounded paired speaker transitions. Leave port B as found.
click:
    LDA sound
    ORA A
    RZ
    DI
    CALL 0x7676
    MVI A,32
pulse:
    DCR A
    JNZ pulse
    CALL 0x7676
    EI
    RET
