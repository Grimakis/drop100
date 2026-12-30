; Entry and five eight-byte CALL continuations. The ROM restores HL with
; POP H after CALL. Point it at the zero immediately before the next line.
    JMP verify
bad:
    .hex 00
begin:
    POP D
    POP H
    LXI H,line89
    PUSH H
    PUSH D
    RET
redraw:
    POP D
    POP H
    LXI H,line110
    PUSH H
    PUSH D
    RET
readkey:
    POP D
    POP H
    LXI H,line120
    PUSH H
    PUSH D
    RET
scores:
    POP D
    POP H
    LXI H,line130
    PUSH H
    PUSH D
    RET
initials:
    POP D
    POP H
    LXI H,line205
    PUSH H
    PUSH D
    RET
; Fixed offset 44. Set up the next round before loading the game.
prepare:
    LXI H,defaults
    LXI D,state
    MVI B,71
copy_state:
    MOV A,M
    STAX D
    INX H
    INX D
    DCR B
    JNZ copy_state
    RET
verify:
    LXI H,expected
    LXI D,0xf5f6
    MVI B,15
    CALL compare
    LXI D,0xfada
    MVI B,96
    CALL compare
    JMP begin
compare:
    LDAX D
    CMP M
    JZ same
    MVI A,1
    STA bad
same:
    INX D
    INX H
    DCR B
    JNZ compare
    RET
