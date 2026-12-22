# Review: always use this checkout's own reference frames

Branch: pr/34-bless-guard · Rounds: 2

Reviewed-SHA: 1f7e3428fe42bad5caf7380e538005948924fbef

## Reviewer findings
- Round 1, blocking, resolved: the first version only checked that xtask belonged to the checkout. With a rebuilt xtask in a copied checkout, `bless` still overwrote the original's frames. The critic reproduced this on main and confirmed the fix on this head.
- Round 1, blocking, resolved: `verify` had the same hole. In a copy with one wrong frame it now fails at `cargo test`, on the copy's own frame.
- Round 2, non-blocking, resolved: `verify` now says `verify failed at: cargo clean` when the clean fails.
- Round 2, non-blocking, listed under Limits in the PR: in a copy with a stale xtask and a fresh `CARGO_TARGET_DIR`, `verify` refuses only at its nested lock check.
- Round 2, style, done: clearer helper name.

## Added by the critic
- Non-blocking, not required: the list of cleaned crates is written by hand, so a future crate whose tests embed their checkout's path would need adding. None exists today.

## Required changes
None

Final verdict: MERGE
