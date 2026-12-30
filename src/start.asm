; Disk version only. This code shares the desired plane until Space.
; Return from empty directly to spawn because the clear erases this routine.
newgame:
    LXI H,7
    SHLD reserve
    XRA A
    STA mode
    LXI H,runmsg
    CALL message
    CALL draw
    STA upcoming
    CALL flush
    LXI H,spawn
    PUSH H
    LXI H,desired
    JMP empty
