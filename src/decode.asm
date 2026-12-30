; Invoked by BASIC with A = destination page, HL = string descriptor.
; The stub itself resides in D%(). The loader patches the destination
; for each 194-byte record. All branch operands are word-aligned.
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
; Consume at most B encoded bytes. An escape at the end cannot fetch
; outside the string. The caller checks the sums before running the game.
pair:
    MOV A,M
    INX H
    CPI 237
    .hex 00
    JC ordinary
    RZ
    CPI 238
    JNZ page
    DCR B
    RZ
    MOV A,M
    INX H
    XRI 128
ordinary:
    SUI 97
    .hex 00
    JMP savebyte
page:
    SUI 239
    ADD C
savebyte:
    STAX D
    INX D
    DCR B
    .hex 00
    JNZ pair
    RET
