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
    MVI A,223
    OUT 0xb9
    IN 0xe8
    CMA
    ANI 240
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
    ; bits 0..7 Z X Space P Left Right Up Down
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
    MVI A,253
    OUT 0xb9
    IN 0xe8
    CMA
    ANI 2
    ORA C
    MOV C,A
    MVI A,254
    OUT 0xb9
    IN 0xe8
    CMA
    ANI 32
    RLC
    ORA C
    MOV C,A
    MOV A,B
    OUT 0xb9
    EI
    ; bits 0,1,5,6 Q S Y N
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
