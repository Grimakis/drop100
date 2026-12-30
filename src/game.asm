; DROP100. Disk BASIC, SCREEN 1, WIDTH 80, CLEAR 256,49152.
entry:
    LDA 0xf5f5
    CPI 192
    RNZ
    LDA 0xf5f4
    ORA A
    RNZ
    LDA 0xf63c
    CPI 80
    RNZ
    LXI H,0
    DAD SP
    SHLD saved
    LXI H,phase
    CALL zero
    LXI H,initial
    LXI D,best
    MVI B,7
    CALL copy
    MVI A,1
    STA sound
    LXI H,0x431d
    SHLD rng
    LXI H,panel
    CALL stream
    LXI H,intro
    CALL stream
    LXI H,shadow
    CALL empty
    MVI A,4
    STA mode
    CALL flush
loop:
    CALL poll
    LDA edge
    STA events
    LDA extra
    STA options
    XRA A
    STA edge
    STA extra
    LDA options
    ANI 2
    CNZ toggle
    LDA mode
    CPI 2
    JZ question
    LDA options
    ANI 1
    JNZ ask
    LDA mode
    CPI 3
    JNC waiting
    LDA events
    ANI 8
    JNZ pause
    LDA mode
    ORA A
    JNZ loop
    LDA events
    ANI 1
    CNZ ccw
    LDA events
    ANI 66
    CNZ cw
    CALL lateral
    LDA events
    ANI 4
    JNZ hard
    LDA events
    ANI 128
    JNZ lower
    LDA held
    ANI 128
    JZ normal
    LDA soft
    ORA A
    JZ lower
normal:
    LDA gravity
    ORA A
    JNZ refresh
lower:
    MVI A,11
    STA soft
    CALL timer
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
    XRA A
    STA mode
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
    MVI A,1
    STA level
    MVI A,5
    STA quota
    LDA rates
    STA speed
    LXI H,runmsg
    CALL stream
    CALL draw
    STA upcoming
    CALL flush
    JMP spawn
pause:
    LDA mode
    XRI 1
    STA mode
    JMP status
ask:
    LDA mode
    STA prior
    MVI A,2
    STA mode
    LXI H,confirm
    CALL stream
    JMP loop
question:
    LDA options
    ANI 32
    JNZ exit
    LDA options
    ANI 65
    JZ loop
    LDA prior
    STA mode
status:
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
    CALL stream
    JMP loop
resume:
    CALL timer
    LXI H,runmsg
    JMP say
toggle:
    LDA sound
    XRI 1
    STA sound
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
    LDA aux
    ORA A
    JNZ release
    LDA held
    ORA A
    JNZ release
    XRA A
    STA 0xffaa
    RET
abort:
    LHLD saved
    SPHL
    RET
flush:
    XRA A
    STA edge
    STA extra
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
