# Website polish: shared JSON writers, controls JSON tests, URL debounce, slider labels, shortcuts, contrast (PR #20)

Branch: pr/20-website-polish · Rounds: 3
Reviewed-SHA: f49b5364100d42a71b031cf5e0ffe013505fb163

## Reviewer report (round 3)

### Blocking
None

### Non-blocking
- PR body, label bullet: "every slider position and registered default shows exactly" was wrong for Lorenz β (8/3 shows as 2.6667, as the body's own table says). Suggested wording given.

### Verified
- Round diff: `main.js` only, +1/−5. The `:focus-visible` guard and its comment are gone; the remaining guard's comment gives only the browser-shortcut reason.
- The keydown handler differs from main's only by `if (e.ctrlKey || e.metaKey || e.altKey) return;`. With no modifier held, Space on a mouse- or Tab-focused button only clicks pause, as on main.
- The other body claims match the code: 150 ms debounced, wrapped `replaceState`; copy link from `app.query()`; labels with at least 4 decimals; DPR watch skipped where `addEventListener` is missing; `showError` via `$`; `--dim` `#7d8590`.
- `node --check`, `cargo test -p ascii-web -p ascii-core -p ascii-cli` (web_details 4), `ascii-cli check`, `lock --check` and `lock-guard origin/main` pass. CI run 50900673296: verify (site smoke: 15 elements, 22 binding methods, frame 60x20), lock-guard and tla pass; review-gate waits for this report.

## Critic report (round 3)

### Reviewer findings
- Body wording for Lorenz β: already fixed in the body; the label formatter in node gives the body's numbers (8/3 → 2.6667, 9.81 → 9.81, 2.65 → 2.65, 12.34 → 12.34, 9.81234 → 9.8123). Every other registered float default has at most 2 decimals. Non-blocking.

### Missed by the reviewer
None

### Required changes for the implementer
None

## Implementer response
- Round 1: the live-value test set `g` to its default (9.81); it now uses 12.34, and the controls test checks the blurb, the parser test rejects a raw tab, and the unreachable bool branch says so. Slider labels rounded to the step's decimals showed the landing page's 9.81 as 9.8; they now round to at least 4 decimals and drop trailing zeros. The DPR watch is optional where `MediaQueryList.addEventListener` is missing.
- Round 2: a `:focus-visible` guard on Space made Space after a mouse click press the clicked button in Chrome, where main already paused (its `preventDefault` stops the button's own activation). The guard is removed; only the Ctrl/Cmd/Alt guard remains, and the body no longer claims a double-press bug.
- Round 3: no changes requested; the body's label wording names Lorenz β's rounded default.

Final verdict: MERGE
