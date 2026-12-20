# Review reports

One file per pull request, named after its branch with `/` replaced by `-` (branch `pr/03-render` → `pr-03-render.md`). The `review-gate` check requires the file and its last line.

```
# <PR title>

Branch: pr/NN-slug · Rounds: <n>

<reviewer report, final round>

<critic report, final round>

## Implementer response
- <what was fixed in earlier rounds, or "No changes requested">

Final verdict: MERGE
```

`Final verdict: MERGE` is written only when the critic's "Required changes" section says "None".
