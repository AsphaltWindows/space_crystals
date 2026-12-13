# Task PA: audit the design change entries still marked "queued" in the Director's plan (read only)

You are verifying bookkeeping for the Space Crystals RTS (Rust workspace: `crates/sim` the deterministic simulation, `crates/game` the Bevy client, `crates/ai` the computer players). **Read only: edit nothing, commit nothing, run no cargo command.** Your report is the deliverable.

## The list
`/home/iv/dev/space_crystals/artifacts/director/plan.md`, section `## Design change entries`: a table whose rows start `| NNNN **Title** | status | …`. Take every row whose status cell (the second column) starts with `queued` (about 47 rows). Skip 0003 (art direction: the art pipeline is genuinely later).

## For each entry
1. Read what it asks: the design change entry `artifacts/designer/changes/NNNN-*.md` (its "What changed", "Implementation impact" and "Verification" sections only; a range like 0189–0196 is several files: read their Verification sections), or the row's title when no file matches.
2. Look for it in the code with `grep -rn` (defs in `crates/sim/src/defs/**`, mechanics in `crates/sim/src/**`, the client in `crates/game/src/**`) and for a test that checks it (`crates/*/tests/**`, `#[test]` beside the code). Read a few lines around a hit, never whole files.
3. If done, find which phase built it, by `grep -n` of a distinctive name in the plan's `## Built` section (near the top of the same file) or `git -C /home/iv/dev/space_crystals log --oneline -S '<distinctive identifier>' -- crates | tail -1` (the oldest commit that added it).

Keep it quick: two or three greps per entry; you're judging "built and tested", "built, untested", "partly built" or "not built", not reviewing quality.

## Report
A table, one line per entry, at most ~110 characters a line:
`NNNN | done / done-untested / partly / not built | evidence (a file, a test name or the phase/commit) | what's missing, if partly or not`
Then at most 5 lines: any entry whose status you couldn't judge, and why.
