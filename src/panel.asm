; One-shot startup routine. The compressed stream and this code may overlap
; the two board planes. No game state or live instructions can overlap.
show_panel:
    MOV A,M
    INX H
    ORA A
    JZ rails
    CPI 27
    JC repeat_panel
    CPI 128
    JC panel_byte
    CPI 153
    JNC panel_byte
    ; 128..152 replace ESC Y and the biased row. Column follows.
    SUI 96
    MOV B,M
    INX H
    CALL cursor
    JMP show_panel
panel_byte:
    CALL put
    JMP show_panel
repeat_panel:
    MOV B,A
    MOV A,M
    INX H
panel_run:
    CALL put
    DCR B
    JNZ panel_run
    JMP show_panel

; Normal video is restored by the stream before the two vertical rails.
rails:
    MVI C,35
rail_row:
    MOV A,C
    MVI B,59
    CALL cursor
    MVI A,245
    CALL put
    MOV A,C
    MVI B,84
    CALL cursor
    MVI A,245
    CALL put
    INR C
    MOV A,C
    CPI 54
    JNZ rail_row
    RET
