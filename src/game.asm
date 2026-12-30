; Common entry after the selected loader owns the workspace.
    LDA 0xf63c
    CPI 80
    RNZ
    LXI H,0
    DAD SP
    SHLD saved
    LXI H,dropguard
    CALL zero
    ; @best
    MVI A,1
    STA sound
    LXI H,0x431d
    SHLD rng
    IN 0xba
    STA originport
    MVI A,4
    STA mode
    LXI H,panel
    CALL show_panel
    LXI H,intro
    CALL message
startlive:
    LXI H,shadow
    CALL empty
    CALL flush
loop:
    CALL poll
    LHLD edge
    SHLD events
    MOV A,H
    CALL flush
    ANI 128
    CNZ toggle
    ; B holds mode until the first action call.
    LDA mode
    MOV B,A
    CPI 2
    JZ question
    LDA options
    ANI 1
    JNZ ask
    MOV A,B
    CPI 3
    JNC waiting
    LDA events
    ANI 8
    JNZ pause
    MOV A,B
    ORA A
    JNZ loop
    LDA options
    ANI 2
    JNZ hold
    LDA events
    ANI 1
    CNZ ccw
    LDA events
    ANI 130
    CNZ cw
    CALL lateral
    LDA events
    ANI 4
    JNZ hard
    ; Only S without either horizontal key selects the soft clock.
    CALL fallclock
    LDA speed
    JNZ due
    INX H
    MVI A,13
due:
    MOV B,A
    MOV A,M
    ORA A
    JNZ refresh
    MOV M,B
    CALL down
    JC lock
refresh:
    LDA dirty
    ORA A
    JZ loop
    CALL paint
    JMP loop
hard:
    CALL down
    JNC hard
    JMP lock
waiting:
    CALL random
    LDA events
    ANI 4
    JZ loop
newgame:
    LXI H,count
    CALL zero
    LXI H,7
    SHLD reserve
    XRA A
    STA mode
    STA effect
    MVI A,2
    STA tempo
    LXI H,desired
    CALL empty
    LXI H,initial
    LXI D,score
    MVI B,7
    CALL copy
    LXI H,initial
    LXI D,lines
    MVI B,3
    CALL copy
    ; Fixed build only. The disk menu initializes speed and level in state.
    MVI A,10
    STA quota
startspeed:
    LXI H,227
    SHLD speed
    LXI H,runmsg
    CALL message
    CALL draw
    STA upcoming
    CALL flush
    JMP spawn
pause:
    MOV A,B
    XRI 1
    JMP setmode
ask:
    MOV A,B
    STA prior
    MVI A,2
    STA mode
    LXI H,confirm
    JMP say
question:
    LXI H,options
    MOV A,M
    ANI 32
    JNZ exit
    MOV A,M
    ANI 65
    JZ loop
    LDA prior
setmode:
    STA mode
    ORA A
    JZ resume
    LXI H,paused
    CPI 1
    JZ say
    LXI H,intro
    CPI 4
    JZ say
    LXI H,lost
say:
    CALL message
    JMP loop
resume:
    CALL timer
    LXI H,runmsg
    JMP say
toggle:
    LXI H,sound
    MOV A,M
    XRI 1
    MOV M,A
    LXI H,off
    JZ switchmsg
    LXI H,on
switchmsg:
    JMP stream
exit:
    LXI H,goodbye
    CALL stream
    CALL fence
release:
    CALL poll
    LHLD held
    MOV A,H
    ORA L
    JNZ release
    STA 0xffaa
    JMP quiet
abort:
    LHLD saved
    SPHL
    JMP quiet
flush:
    LXI H,0
    SHLD edge
    RET
timer:
    LDA speed
    STA gravity
    RET
zero:
    LXI D,state_end
zeroone:
    MVI M,0
    INX H
    MOV A,L
    CMP E
    JNZ zeroone
    RET
empty:
    MVI B,228
blank:
    MVI M,32
    INX H
    DCR B
    JNZ blank
    RET
copy:
    MOV A,M
    STAX D
    INX H
    INX D
    DCR B
    JNZ copy
    RET
message:
    PUSH H
    LXI H,banner
    CALL stream
    POP H
    CALL stream
    LXI H,plain
