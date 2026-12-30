# Handover, main session (2026-12-30)

Halted for usage. Agents write HANDOVER_join.md (here) and ../chains_branch/HANDOVER_branch.md.

- Done and checked: chain hooked to an engine, `../chains_hooked/` (README there), `NOTES.md` section 6c.
- Tried: lengthen engine + 3 layers + engine (144 blocks, PL20-25) by copying layer 3, n = 1..40, shifted in time by 3 gt per layer.
  All broke (tested at push limit 21 only). The kicks were a guess from the 3-layer pattern. Not a proof that it can't be done.
  Next: take the middle layers and kicks from a long chain of the same kind that already runs (not from copies), then fit the two ends.
- Uncommitted in git: the PL notation, the website's push-limit cache (search/limits.tsv, tools/src/pl.rs), deeper start detection on import
  (tools/src/starting.rs). Tests passed after the notation change; the cache change was built and run only.

- Main session re-ran closed/b1 (211 blocks, 900 gt, 4 in 15 for every block): PL18-25 (17 and 26-30 break). The agent reported PL18-20.22.24.
