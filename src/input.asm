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
    CALL fallclock
countdown:
    MOV A,M
    SUB C
    JNC storetime
    XRA A
storetime:
    MOV M,A
    INX H
    DCR B
    JNZ countdown
    PUSH D
    CALL music
    ; Keep the ROM keyboard queue from feeding commands to BASIC.
    DI
    XRA A
    STA 0xffaa
    IN 0xb9
    MOV B,A
    ; Sample each PA strobe once. A S D become bits 4..6.
    MVI A,253
    CALL scanport
    MOV D,A
    ANI 7
    RLC
    RLC
    RLC
    RLC
    MOV C,A
    MOV A,D
    ANI 192
    RLC
    RLC
    ORA C
    MOV C,A
    MVI A,251
    CALL scanport
    MOV D,A
    ANI 2
    RRC
    RRC
    ORA C
    MOV C,A
    MVI A,254
    CALL scanport
    MOV E,A
    ANI 3
    ORA C
    MOV C,A
    MVI A,191
    CALL scanport
    ; PA6 bit 7 is Enter, bit 0 is Space. Save Enter in bit 1.
    RLC
    RLC
    MOV H,A
    ANI 4
    ORA C
    MOV C,A
    MVI A,247
    CALL scanport
    ANI 2
    RLC
    RLC
    ORA C
    MOV C,A
    MOV A,B
    OUT 0xb9
    MOV B,H
    EI
    ; bits 0..7 Z/J X/K Space P A S D W
    ; Mask S carried across a lock until the physical key is released.
    LXI H,dropguard
    MOV A,C
    ANA M
    MOV M,A
    CMA
    ANA C
    MOV C,A
    INX H
    CALL latch
    ; Auxiliary bits 0/1/5/6/7: Q, Enter, Y, N, M.
    MOV A,D
    ANI 33
    MOV C,A
    MOV A,E
    ANI 96
    RLC
    ORA C
    MOV C,A
    MOV A,B
    ANI 2
    ORA C
    MOV C,A
    ; The first latch leaves HL at edge, one byte beyond aux.
    DCX H
    CALL latch
    POP D
    POP H
polldone:
    POP B
    RET

scanport:
    OUT 0xb9
    IN 0xe8
    CMA
    RET
latch:
    MOV A,M
    CMA
    ANA C
    MOV M,C
    INX H
    INX H
    ORA M
    MOV M,A
    RET

; Select consecutive timers for poll and the main loop. On S alone,
; skip gravity but continue ticking repeat and soft. Z identifies this case.
fallclock:
    LXI H,gravity
    MVI B,3
    LDA held
    ANI 112
    CPI 32
    RNZ
    INX H
    MVI B,2
    RET
