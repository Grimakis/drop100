; Enter from Disk BASIC with interrupts enabled. A = byte.
; Preserve BC, DE, HL. Abort the complete run on handshake failure.
put:
    PUSH PSW
    CALL poll
    CALL ready
    XRA A
    OUT 0x81
    POP PSW
transmit:
    OUT 0x80
    RET

ready:
    PUSH D
    LXI D,0
retry:
    IN 0x82
    ANI 0xa7
    CPI 128
    JZ available
    MOV A,E
    ANI 7
    CZ poll
    DCX D
    MOV A,D
    ORA E
    JNZ retry
    JMP abort
available:
    POP D
    RET

; HL points at a NUL-terminated display stream
stream:
    MOV A,M
    ORA A
    RZ
    CALL put
    INX H
    JMP stream

; A mode change cannot complete until the display queue empties.
; Read a real line, consuming width, characters and attributes.
fence:
    CALL ready
    MVI A,1
    OUT 0x81
    MVI A,107
    OUT 0x80
    CALL receive
ack:
    CPI 40
    JZ widthok
    CPI 80
    JNZ abort
widthok:
    ADD A
    MOV B,A
drain:
    MOV A,B
    ANI 7
    CZ poll
    CALL receive
    DCR B
    JNZ drain
    XRA A
    OUT 0x81
    RET
receive:
    LXI D,0
rx:
    IN 0x82
    ANI 32
    JNZ got
    MOV A,E
    ANI 7
    CZ poll
    DCX D
    MOV A,D
    ORA E
    JNZ rx
    JMP abort
got:
    IN 0x80
    RET

; Isolated PA6 scan. Save the shared 8155 latch around the strobe.
poll:
    PUSH B
    DI
    IN 0xb9
    MOV B,A
    MVI A,191
    OUT 0xb9
sample:
    IN 0xe8
    CMA
    STA keys
    MOV A,B
    OUT 0xb9
    EI
    POP B
    RET
