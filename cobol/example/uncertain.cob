       >>source format free
identification division.
program-id. uncertain-example.
data division.
working-storage section.
copy "rm-types.cpy".
copy "rm-uncertain.cpy".
01 plain-result usage comp-2.
01 note-text based pic x(256).
procedure division.
    *> Plain calls keep their signature and result.
    move 4 to rm-value-u(1)
    move 2 to rm-value-u(2)
    call static "rm_beams_influence_reaction_a" using
        by value rm-value-u(1) rm-value-u(2)
        by reference plain-result rm-beams-error-detail
        returning rm-status-u
    end-call
    if rm-status-u not = 0 move 1 to return-code stop run end-if
    initialize rm-deviations-u
    perform rm-beams-influence-reaction-a-u
    if rm-status-u not = 0 or rm-out-value-u(1) not = plain-result
        move 1 to return-code stop run
    end-if
    if rm-out-std-dev-u(1) not = 0 move 1 to return-code stop run end-if
    move 0.01 to rm-value-u(2) rm-std-dev-u(2)
    perform rm-beams-influence-reaction-a-u
    if rm-status-u not = 0 or function mod(rm-note-u(1), 256) not = 1
        move 1 to return-code stop run
    end-if
    perform rm-beams-note-text-u
    set address of note-text to rm-note-pointer-u
    if note-text(1:10) not = "near_limit"
        move 1 to return-code stop run
    end-if
    *> Input position 2 is load_x, in the order of the plain call.
    if function integer(rm-note-u(1) / 256) not = 2
        move 1 to return-code stop run
    end-if
    display "near_limit: load_x" end-display
    display "value " rm-out-value-u(1) end-display
    move -1 to rm-std-dev-u(1)
    perform rm-beams-influence-reaction-a-u
    if function mod(rm-status-u, 256) not = 1 or rm-field(1:7) not = "std_dev"
        move 1 to return-code stop run
    end-if
    move 0 to rm-std-dev-u(1)
    move -4 to rm-value-u(1)
    perform rm-beams-influence-reaction-a-u
    if rm-status-u = 0 or rm-field(1:4) not = "span"
        move 1 to return-code stop run
    end-if
    *> At a point load, shear is unavailable while moment remains available.
    initialize rm-inputs-u rm-deviations-u
    move 0 to rm-kind-u
    move 4 to rm-value-u(1)
    move 2 to rm-value-u(2) rm-value-u(4) rm-value-u(5)
    move 8 to rm-value-u(3)
    move 3 to rm-value-u(6)
    move 0.01 to rm-std-dev-u(2)
    perform rm-beams-at-u
    if rm-status-u not = 0 or function mod(rm-note-u(1), 256) not = 2
        move 1 to return-code stop run
    end-if
    if function mod(rm-note-u(2), 256) not = 1
        move 1 to return-code stop run
    end-if
    perform rm-beams-note-text-u
    set address of note-text to rm-note-pointer-u
    if note-text(1:11) not = "unavailable"
        move 1 to return-code stop run
    end-if
    display "COBOL uncertainty example passed" end-display
    goback.
copy "rm-uncertain-calls.cpy".
