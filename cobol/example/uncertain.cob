       >>source format free
identification division.
program-id. uncertain-example.
data division.
working-storage section.
copy "rm-types.cpy".
copy "rm-uncertain.cpy".
01 plain-result usage comp-2.
01 note-text based pic x(256).
01 result-text pic -(9)9.99999.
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
    display "near_limit: load_x"
    move rm-out-value-u(1) to result-text
    display "value " function trim(result-text)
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
    display "COBOL uncertainty example passed"
    goback.
copy "rm-uncertain-calls.cpy".
