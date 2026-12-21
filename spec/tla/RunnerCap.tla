--------------------------- MODULE RunnerCap ---------------------------
(***************************************************************************)
(* The tick cap of the Runner model, pinned (a follow-up from the PR #4   *)
(* review). Runner.tla's Conservation only constrains frames below the    *)
(* cap, so a model that kept the remainder at the cap, or capped only     *)
(* above MaxTicks, still passed. Runner.tla is locked whole, so the       *)
(* property lives here, checked against the same Spec.                    *)
(***************************************************************************)
EXTENDS Runner

\* A running frame that owes MaxTicks or more runs exactly MaxTicks and
\* drops the whole backlog; one that owes fewer runs exactly what it owes.
CapDropsBacklog ==
    [][ \A f \in 0..MaxF :
            (Frame(f) /\ ~paused) =>
                LET owed == (acc + f * speed) \div D
                IN IF owed >= MaxTicks
                      THEN tick' = tick + MaxTicks /\ lastRun' = MaxTicks /\ acc' = 0
                      ELSE tick' = tick + owed /\ lastRun' = owed
      ]_vars
=============================================================================
