; One-shot startup routine. The compressed stream and this code may overlap
; the two board planes. No game state or live instructions can overlap.
show_panel:
    MOV A,M
    INX H
    ORA A
    RZ
    CPI 27
    JC repeat_panel
    CPI 128
    JC panel_byte
    CPI 153
    JNC panel_byte
    ; 128..152 replace ESC Y and the biased row. Column follows.
    MOV B,A
    MVI A,27
    CALL put
    MVI A,89
    CALL put
    MOV A,B
    SUI 96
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
