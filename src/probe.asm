entry:
    LXI H,0
    DAD SP
    SHLD saved
    LXI H,test40
    CALL stream
    CALL fence
    LXI H,setup
    CALL stream
    CALL fence
    MVI A,8
    STA trials
series:
    CALL baseline
    CALL single
    CALL position
    CALL switches
    CALL inverse
    CALL solid
    CALL span24
    CALL sequential
    CALL rom64
    LDA trials
    DCR A
    STA trials
    JNZ series
    CALL clear
    CALL full
    CALL clear
    CALL extended
    CALL clear
    CALL panel
    LXI H,desired
    MVI B,228
init:
    MVI M,32
    INR H
    MVI M,32
    DCR H
    INR L
    DCR B
    JNZ init
    LXI D,frames
    MVI A,84
    STA count
animate:
    PUSH D
    MVI C,32
    CALL stamp
    MVI C,239
    CALL stamp
    CALL render
submitted:
    CALL fence
    POP D
    LXI H,5
    DAD D
    XCHG
; Pace the demonstration using changes of the ROM scan divider.
    MVI B,4
    LDA 0xff8f
pace:
    MOV C,A
waittick:
    CALL poll
    LDA 0xff8f
    CMP C
    JZ waittick
    DCR B
    JNZ pace
    LDA count
    DCR A
    STA count
    JNZ animate
    LXI H,restore
    CALL stream
    CALL fence
finish:
    RET
abort:
    LHLD saved
    SPHL
    RET
stamp:
    MVI B,5
    LXI H,desired
stampone:
    LDAX D
    INX D
    MOV L,A
    MOV M,C
    DCR B
    JNZ stampone
    RET

; 64 characters through the system ROM and Disk BASIC display hook
rom64:
    MVI B,64
romloop:
    CALL poll
    PUSH B
    MVI A,82
    CALL 0x4b44
    POP B
    DCR B
    JNZ romloop
rom64_end:
    JMP fence
full:
    LXI H,fullsetup
    CALL stream
    LXI B,2000
fill:
    MVI A,70
    CALL put
    DCX B
    MOV A,B
    ORA C
    JNZ fill
full_end:
    JMP fence
