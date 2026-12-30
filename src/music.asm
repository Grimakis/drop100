; C elapsed RTC ticks. One sixteenth lasts 51 units, two or three per tick.
music:
    ; Muted yields FF. Of modes 0..4 only play (0) and loss (3)
    ; have even parity. Confirmation suspends either score.
    LDA sound
    DCR A
    LXI H,mode
    ORA M
    JM hush
    JPO hush
    ; A four-line clear borrows the timer for a stepped rising sweep.
    ; Music position freezes. Key scans and gravity continue as usual.
    LXI H,effect
    MOV A,M
    ORA A
    JZ melody
    SUB C
    JNC sweep
    XRA A
sweep:
    MOV M,A
    JZ quiet
    RRC
    RRC
    RRC
    ANI 14
    ADI 68
    DI
    MOV B,A
    XRA A
    OUT 0xbc
    MOV A,B
    JMP highbyte
melody:
    LHLD tempo
    MOV B,L
    MOV A,H
clocknote:
    SUB B
    DCR C
    JNZ clocknote
    STA beat
    ; Values 205..255 indicate underflow. Preserve overshoot.
    CPI 205
    JNC nextnote
    ; Keep articulation at 12 ticks for the normal-speed ending.
    CPI 12
    JC hush
    DCR B
    RZ
    CPI 24
    RNC
hush:
    LDA speaker
    ORA A
    RZ
quiet:
    XRA A
    STA speaker
    ; Restore the entry latch and the system serial timer as ROM SOUND does.
    DI
    LDA originport
    OUT 0xba
    CALL 0x6e83
    EI
    RET
nextnote:
    LDA note
lookup:
    MOV E,A
    MVI D,0
    LXI H,tune
    DAD D
    MOV A,M
    ORA A
    JNZ playnote
    ; Stay on the terminator during game over, never enter phrase order.
    LDA mode
    ORA A
    JNZ hush
    LXI H,phrase
    INR M
    MOV A,M
    CPI 12
    JNZ part
    XRA A
    MOV M,A
part:
    MOV E,A
    LXI H,order
    DAD D
    MOV A,M
    JMP lookup
playnote:
    INX D
    MOV B,A
    MOV A,E
    STA note
    ; The two high bits select sixteenth, sextuplet, eighth or quarter.
    MOV A,B
    RLC
    RLC
    ANI 3
    MOV E,A
    LXI H,durations
    DAD D
    MOV A,M
lengthset:
    LXI H,beat
    ADD M
    MOV M,A
    MOV A,B
    ANI 62
    JZ quiet
    DCR A
    DCR A
    MOV E,A
    LXI H,pitches
    DAD D
    DI
    MOV A,M
    OUT 0xbc
    INX H
    MOV A,M
highbyte:
    OUT 0xbd
    ; Continuous square wave on the 81C55. PB5 gates it with PB2 low.
    MVI A,195
    OUT 0xb8
    IN 0xba
    ANI 248
    ORI 32
    OUT 0xba
    STA speaker
    EI
    RET

; A short direct-drive burst while the timer continues in phase.
; Two edges for a successful turn, six for a placement. B, C, D scratch.
turnclick:
    MVI B,2
click:
    LDA sound
    ORA A
    RZ
    DI
    IN 0xba
    MOV C,A
    ORI 4
pulse:
    XRI 32
    OUT 0xba
    MVI D,32
pulsewait:
    DCR D
    JNZ pulsewait
    DCR B
    JNZ pulse
    MOV A,C
    OUT 0xba
    EI
    RET
