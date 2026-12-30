; Draw without replacement. Rejection at 252 for 7,6,4,3,2
; and 250 for 5 keeps the reduction unbiased over a byte.
draw:
    LDA count
    ORA A
    JNZ pick
    LXI H,bag
refill:
    MOV M,A
    INX H
    INR A
    CPI 7
    JNZ refill
    STA count
pick:
    MOV B,A
    MVI C,252
    CPI 5
    JNZ roll
    MVI C,250
roll:
    CALL random
    CMP C
    JNC roll
modulo:
    SUB B
    JNC modulo
    ADD B
    LXI H,bag
    ADD L
    MOV L,A
    MOV C,M
    DCR B
    MOV A,B
    STA count
    LXI D,bag
    ADD E
    MOV E,A
    LDAX D
    MOV M,A
    MOV A,C
    RET
; 16-bit Galois LFSR, advance eight steps per sample
random:
    PUSH B
    LHLD rng
    MVI B,8
rngbit:
    MOV A,H
    ORA A
    RAR
    MOV H,A
    MOV A,L
    RAR
    MOV L,A
    JNC rngnext
    MOV A,H
    XRI 180
    MOV H,A
rngnext:
    DCR B
    JNZ rngbit
    SHLD rng
    MOV A,L
    POP B
    RET

spawn:
    LDA upcoming
    STA piece
    CALL draw
    STA upcoming
    MVI A,4
    STA tx
    XRA A
    STA ty
    STA tr
    CALL attempt
    JC overflow
    ; A drop pressed before the new piece is visible belongs to the old load.
    LDA edge
    ANI 251
    STA edge
    CALL paint
    CALL instruments
    CALL timer
    MVI A,11
    STA soft
    JMP loop
overflow:
    CALL render
    CALL instruments
    MVI A,3
    STA mode
    LXI H,lost
    CALL stream
    CALL flush
    JMP loop
lateral:
    LDA events
    ANI 48
    JNZ first
    LDA held
    ANI 48
    JNZ heldmove
    XRA A
    STA repeat
    RET
heldmove:
    MOV B,A
    LDA repeat
    ORA A
    RNZ
    MVI A,16
    JMP slide
first:
    MOV B,A
    MVI A,50
slide:
    STA repeat
    MOV A,B
    CPI 48
    RZ
    CALL prepare
    MOV A,B
    CPI 16
    LDA x
    JZ left
    INR A
    JMP slideto
left:
    DCR A
slideto:
    STA tx
    JMP attempt
down:
    CALL prepare
    LXI H,ty
    INR M
    JMP attempt
prepare:
    LHLD x
    SHLD tx
    LDA turn
    STA tr
    RET
cw:
    CALL prepare
    INR A
    JMP rotate
ccw:
    CALL prepare
    DCR A
rotate:
    ANI 3
    STA tr
    CALL attempt
    JNC turned
    LDA x
    DCR A
    STA tx
    CALL attempt
    JNC turned
    LDA x
    INR A
    STA tx
    CALL attempt
    JNC turned
    LDA x
    SUI 2
    STA tx
    CALL attempt
    JNC turned
    LDA x
    SUI 3
    STA tx
    CALL attempt
    RC
turned:
    JMP click

; Validate all four cells before committing position. Carry = blocked.
attempt:
    LDA piece
    ADD A
    ADD A
    MOV B,A
    LDA tr
    ADD B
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
    CPI 19
    JNC blocked
    INX H
    PUSH H
    MOV L,A
    ADD A
    ADD L
    ADD A
    ADD A
    ADD C
    STAX D
    INX D
    LXI H,desired
    MOV L,A
    MOV A,M
    POP H
    CPI 32
    JNZ blocked
    DCR B
    JNZ check
    LHLD tx
    SHLD x
    LDA tr
    STA turn
    LXI H,test
    LXI D,cells
    MVI B,4
    CALL copy
    MVI A,1
    STA dirty
    ORA A
    RET
blocked:
    STC
    RET

; Active ink exists in desired only during the differential pass.
paint:
    CALL stamp_piece
    CALL render
    XRA A
    STA dirty
    MVI A,32
    JMP stamp

; Falling and settled crates share the same tile table.
stamp_piece:
    LDA piece
    MOV E,A
    MVI D,0
    LXI H,tiles
    DAD D
    MOV A,M
stamp:
    LXI D,cells
    LXI H,desired
    MOV C,A
    MVI B,4
stampone:
    LDAX D
    MOV L,A
    MOV M,C
    INX D
    DCR B
    JNZ stampone
    RET
