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
    ; The selected count is stored after the draw.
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

; A hold is consumed until the next lock. Only an empty slot draws.
hold:
    LXI H,used
    MOV A,M
    ORA A
    JNZ loop
    INR M
    DCX H
    LDA piece
    MOV B,M
    MOV M,A
    MOV A,B
    CPI 7
    JZ spawn
    STA piece
    JMP resetpose
spawn:
    LDA upcoming
    STA piece
    CALL draw
    STA upcoming
resetpose:
    LXI H,4
    SHLD tx
    XRA A
    STA tr
    CALL attempt
    JC overflow
    ; A drop pressed before the new piece is visible belongs to the old load.
    LXI H,edge
    MOV A,M
    ANI 251
    MOV M,A
    MVI A,32
    STA dropguard
    CALL paint
    CALL instruments
    CALL timer
    JMP loop
overflow:
    CALL render
    CALL instruments
    CALL flush
    XRA A
    STA effect
    ; One unit per tick doubles the normal note values for the coda.
    INR L   ; flush returned HL=0
    SHLD tempo
    MVI A,225
    STA note
    MVI A,3
    JMP setmode
lateral:
    LDA events
    ANI 80
    JNZ first
    LDA held
    ANI 80
    JNZ heldmove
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
    CPI 80
    RZ
    CALL prepare
    MOV A,B
    ; A = 16 or 64. Carry selects a signed step of -1 or +1.
    CPI 64
    SBB A
    ORI 1
    LXI H,x
    ADD M
slideto:
    STA tx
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
    LXI H,kicks
    MVI B,5
kick:
    LDA x
    ADD M
    STA tx
    PUSH B
    PUSH H
    CALL attempt
    POP H
    POP B
    JNC turnclick
    INX H
    DCR B
    JNZ kick
    RET
kicks:
    .hex 00ff01fefd

; Validate all four cells before committing position. Carry = blocked.
down:
    CALL prepare
    LXI H,ty
    INR M
attempt:
    LDA piece
    ADD A
    ADD A
    MOV B,A
    LDA tr
    ADD B
    ; @coordinates
    CPI 19
    JNC blocked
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
    ; Commit x, y, rotation and all four cell indices together.
    LXI H,tx
    LXI D,x
    MVI B,7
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
    CALL tile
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
