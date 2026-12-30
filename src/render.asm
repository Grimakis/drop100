; Compare page-aligned 12x19 desired and shadow planes.
; Each entry is a glyph repeated twice. No attribute transitions.
; B,C are biased CRT coordinates, L is the logical index.
render:
    LXI H,desired
    MVI B,35
row:
    CALL poll
    MVI C,60
scan:
    CALL compare
    JZ advance
    MVI A,27
    CALL put
    MVI A,89
    CALL put
    MOV A,B
    CALL put
    MOV A,C
    CALL put
span:
    MOV A,M
    CALL put
    CALL put
    INR H
    MOV M,A
    DCR H
    INR L
    INR C
    INR C
    MOV A,C
    CPI 84
    JZ nextrow
    CALL compare
    JNZ span
advance:
    INR L
    INR C
    INR C
    MOV A,C
    CPI 84
    JNZ scan
nextrow:
    INR B
    MOV A,B
    CPI 54
    JNZ row
    RET
compare:
    INR H
    MOV A,M
    DCR H
    CMP M
    RET
