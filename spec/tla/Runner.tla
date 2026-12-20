---------------------------- MODULE Runner ----------------------------
(***************************************************************************)
(* The fixed-timestep loop in crates/ascii-core/src/runner.rs.            *)
(*                                                                         *)
(* Time is counted in integer quanta: one simulation tick is D quanta and *)
(* a frame brings 0..MaxF quanta of wall-clock time, scaled by the speed. *)
(* TLC checks every reachable state for small constants. The property     *)
(* test `runner_conforms_to_the_tla_model` in                             *)
(* crates/ascii-core/tests/core_spec.rs replays random action sequences   *)
(* on the real Runner and asserts the same invariants.                    *)
(***************************************************************************)
EXTENDS Naturals

CONSTANTS D,         \* quanta per tick
          MaxTicks,  \* MAX_TICKS_PER_FRAME
          MaxF,      \* largest frame duration, in quanta
          Speeds,    \* allowed speed multipliers
          TickBound  \* state constraint so the model is finite

VARIABLES tick, acc, paused, speed, lastRun, lastF, lastPaused

vars == <<tick, acc, paused, speed, lastRun, lastF, lastPaused>>

TypeOK ==
    /\ tick \in Nat
    /\ acc \in Nat
    /\ paused \in BOOLEAN
    /\ speed \in Speeds
    /\ lastRun \in 0..MaxTicks
    /\ lastF \in 0..MaxF
    /\ lastPaused \in BOOLEAN

Init ==
    /\ tick = 0
    /\ acc = 0
    /\ paused = FALSE
    /\ speed \in Speeds
    /\ lastRun = 0
    /\ lastF = 0
    /\ lastPaused = FALSE

(* advance(real_dt): pay whole ticks, cap at MaxTicks and drop backlog.   *)
Frame(f) ==
    /\ lastF' = f
    /\ lastPaused' = paused
    /\ UNCHANGED <<paused, speed>>
    /\ IF paused
          THEN /\ lastRun' = 0
               /\ UNCHANGED <<tick, acc>>
          ELSE LET a     == acc + f * speed
                   owed  == a \div D
               IN IF owed >= MaxTicks
                     THEN /\ tick' = tick + MaxTicks
                          /\ acc' = 0
                          /\ lastRun' = MaxTicks
                     ELSE /\ tick' = tick + owed
                          /\ acc' = a % D
                          /\ lastRun' = owed

(* step_once(): one tick, paused or not; the accumulator is untouched.    *)
StepOnce ==
    /\ tick' = tick + 1
    /\ lastRun' = 0 /\ lastF' = 0 /\ lastPaused' = paused
    /\ UNCHANGED <<acc, paused, speed>>

TogglePause ==
    /\ paused' = ~paused
    /\ lastRun' = 0 /\ lastF' = 0 /\ lastPaused' = paused
    /\ UNCHANGED <<tick, acc, speed>>

SetSpeed(s) ==
    /\ speed' = s
    /\ lastRun' = 0 /\ lastF' = 0 /\ lastPaused' = paused
    /\ UNCHANGED <<tick, acc, paused>>

(* reset(): back to tick 0; paused and speed are kept.                    *)
Reset ==
    /\ tick' = 0 /\ acc' = 0
    /\ lastRun' = 0 /\ lastF' = 0 /\ lastPaused' = paused
    /\ UNCHANGED <<paused, speed>>

Next ==
    \/ \E f \in 0..MaxF : Frame(f)
    \/ StepOnce
    \/ TogglePause
    \/ \E s \in Speeds : SetSpeed(s)
    \/ Reset

Spec == Init /\ [][Next]_vars

-----------------------------------------------------------------------------
(* Invariants. Each one mirrors a contract on Runner.                     *)

\* Runner invariant: 0 <= acc < dt.
AccBounded == acc < D

\* advance ensures n <= MAX_TICKS_PER_FRAME.
RunBounded == lastRun <= MaxTicks

\* advance ensures !paused || n == 0.
PausedMeansFrozen == lastPaused => lastRun = 0

\* No starvation: a running frame that brings at least one tick of
\* simulated time always runs at least one tick.
FrameMakesProgress == (~lastPaused /\ lastF * speed >= D) => lastRun >= 1

\* Conservation (action property): a running frame never runs more ticks
\* than its simulated time pays for, and below the cap turns exactly that
\* time into ticks plus remainder; paused frames, TogglePause and SetSpeed
\* change neither tick nor remainder; StepOnce runs one tick and keeps the
\* remainder; Reset clears it.
Conservation ==
    [][ /\ \A f \in 0..MaxF :
              (Frame(f) /\ ~paused) => tick' * D <= tick * D + acc + f * speed
        /\ \A f \in 0..MaxF :
              (Frame(f) /\ ~paused /\ lastRun' < MaxTicks)
                  => tick' * D + acc' = tick * D + acc + f * speed
        /\ \A f \in 0..MaxF : (Frame(f) /\ paused) => (tick' = tick /\ acc' = acc)
        /\ TogglePause => (tick' = tick /\ acc' = acc)
        /\ \A s \in Speeds : SetSpeed(s) => (tick' = tick /\ acc' = acc)
        /\ StepOnce => (tick' = tick + 1 /\ acc' = acc)
        /\ Reset => acc' = 0
      ]_vars

Constraint == tick <= TickBound
=============================================================================
