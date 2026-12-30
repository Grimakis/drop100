lock:
    XRA A
    STA used
    MVI B,6
    CALL click
    CALL stamp_piece
    CALL compact
    CALL account
    ; Only settled cells after dispatch. Rows 19..14 are indices 0..71.
    LXI H,desired
    MVI B,72
    MVI A,32
danger:
    CMP M
    JNZ height
    INX H
    DCR B
    JNZ danger
height:
    MVI A,2
    JZ settempo
    INR A
settempo:
    STA tempo
    JMP spawn

; Scan bottom to top. HL is the source end and DE the destination end.
compact:
    XRA A
    STA removed
    LXI H,desiredlast
    MOV D,H
    MOV E,L
    MVI B,19
inspect:
    PUSH H
    MVI C,12
inspectcell:
    MOV A,M
    CPI 32
    JZ keep
    DCX H
    DCR C
    JNZ inspectcell
    LXI H,removed
    INR M
    POP H
    MOV A,L
    SUI 12
    MOV L,A
    JMP morerows
keep:
    POP H
    MVI C,12
moverow:
    MOV A,M
    STAX D
    DCX H
    DCX D
    DCR C
    JNZ moverow
morerows:
    DCR B
    JNZ inspect
    MOV A,E
    INR A
    RZ
    MOV B,A
    LXI H,desired
    JMP blank

account:
    CALL ten
    LDA removed
    ORA A
    JNZ dispatch
    STA chain
    JMP record
dispatch:
    MOV B,A
    MOV C,A
    CPI 4
    JNZ ordinaryclear
    ; Expand sound bit zero to a mask. Muted clears cannot queue audio.
    LDA sound
    RRC
    SBB A
    ANI 112
    STA effect
ordinaryclear:
    XRA A
square:
    ADD C
    DCR B
    JNZ square
    ADD A
    LXI H,chain
    ADD M
    MOV B,A
    MOV A,M
    CPI 99
    JZ award
    INR M
award:
    MVI C,5
addten:
    CALL ten
    DCR C
    JNZ addten
    DCR B
    JNZ award
    LDA removed
    MOV B,A
shipment:
    LXI H,lines1
    MVI D,3
    CALL increment
    LXI H,quota
    DCR M
    JNZ counted
    MVI M,10
    ; Count rows individually so multi-row clears carry past a threshold.
    LXI H,level
    MOV A,M
    CPI 20
    JZ counted
    INR M
    MOV E,M
    MVI D,0
    LXI H,rates
    DAD D
    MOV A,M
    STA speed
counted:
    DCR B
    JNZ shipment
record:
    LXI H,score
    LXI D,best
    MVI B,6
higher:
    LDAX D
    CMP M
    JC copy    ; Equal prefix already matches. Copy B remaining digits.
    RNZ
    INX D
    INX H
    DCR B
    JNZ higher
    RET
ten:
    LXI H,score10
    MVI D,5
increment:
    INR M
    MOV A,M
    CPI 58
    RNZ
    MVI M,48
    DCX H
    DCR D
    JNZ increment
    RET

instruments:
    MVI A,37
    CALL field
    LXI H,score
    CALL stream
    MVI A,40
    CALL field
    LXI H,best
    CALL stream
    MVI A,44
    CALL field
    LXI H,lines
    CALL stream
    MVI A,47
    CALL field
    LDA level
    CALL number
    MVI A,50
    CALL field
    MVI A,120
    CALL put
    LDA chain
    CALL number
    LDA reserve
    MVI B,43
    CALL preview
    LDA upcoming
    MVI B,38
preview:
    CALL tile
    MOV C,M
    LXI H,previews
    DAD D
    DAD D
    MOV A,B
    PUSH B
    CALL eight
    POP B
    MOV A,B
    INR A
eight:
    MVI B,93
    CALL cursor
    MOV D,M
    INX H
    MVI B,8
moreink:
    MOV A,D
    ADD A
    MOV D,A
    MVI A,32
    JNC space
    MOV A,C
space:
    CALL put
    DCR B
    JNZ moreink
    RET
field:
    MVI B,44
cursor:
    PUSH PSW
    MVI A,27
    CALL put
    MVI A,89
    CALL put
    POP PSW
    CALL put
    MOV A,B
    JMP put
number:
    MVI B,47
tens:
    INR B
    SUI 10
    JNC tens
    ADI 58
    MOV C,A
    MOV A,B
    CALL put
    MOV A,C
    JMP put

tile:
    MOV E,A
    MVI D,0
    LXI H,tiles
    DAD D
    RET
