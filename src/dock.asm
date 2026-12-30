lock:
    LDA piece
    MOV E,A
    MVI D,0
    LXI H,tiles
    DAD D
    MOV A,M
    CALL stamp
    CALL click
    CALL compact
    CALL account
    JMP spawn

; Scan bottom to top. HL is the source end and DE the destination end.
compact:
    XRA A
    STA removed
    LXI H,desired
    MVI L,227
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
    POP H
    MOV A,L
    SUI 12
    MOV L,A
    LDA removed
    INR A
    STA removed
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
    XRA A
square:
    ADD C
    DCR B
    JNZ square
    ADD A
    MOV B,A
    LDA chain
    ADD B
    MOV B,A
    LDA chain
    CPI 99
    JZ award
    INR A
    STA chain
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
    MVI M,5
    LDA level
    CPI 12
    JZ counted
    INR A
    STA level
    DCR A
    MOV E,A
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
    JC newbest
    RNZ
    INX D
    INX H
    DCR B
    JNZ higher
    RET
newbest:
    LXI H,score
    LXI D,best
    MVI B,6
    JMP copy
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
    LXI H,pointspos
    CALL stream
    LXI H,score
    CALL stream
    LXI H,bestpos
    CALL stream
    LXI H,best
    CALL stream
    LXI H,linepos
    CALL stream
    LXI H,lines
    CALL stream
    LXI H,levelpos
    CALL stream
    LDA level
    CALL number
    LXI H,chainpos
    CALL stream
    MVI A,120
    CALL put
    LDA chain
    CALL number
    LDA upcoming
    ADD A
    ADD A
    ADD A
    ADD A
    MOV E,A
    MVI D,0
    LXI H,previews
    DAD D
    XCHG
    LXI H,nextpos
    CALL stream
    CALL eight
    LXI H,nextrowpos
    CALL stream
eight:
    MVI B,8
moreink:
    LDAX D
    CALL put
    INX D
    DCR B
    JNZ moreink
    RET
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
