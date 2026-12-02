<!-- Fill each part before the merge; delete a part only when it does not apply. Rules: docs/review.md "PR body". -->

## What and why

<!-- Two or three lines: what a user sees change, and why. Then the links. -->

Brief: docs/briefs/NNNN-slug.md · bd: psh-xxx · Decision: spec/decisions/NNNN (if any)

-
-

## Checks (dev-02, on <sha>)

`flock -o /home/omega24/tmp/m4-gate.lock nix develop -c sh -c "make check MUTANTS_JOBS=8 BASE=origin/main"`: exit 0

    <test summary line>
    <mutants line>

`nix build .#psh`: exit 0

| Suite | Before | After |
|---|---|---|
| yash-m1 | | |
| smoosh | | |
| own | | |
| l2, l3, compat | | |

## Red and green

| Test or case | Failure before the change |
|---|---|
| | |

Lines: source +N net, tests +N net (budget N / N).

## Review

<!-- Each finding: severity, one line, how it was fixed (commit). Or "No review: <reason>". -->

## Differences from the brief and open points

<!-- Choices the worker or the user made on the way; follow-up issues filed. "None" is fine. -->

## Docs

<!-- The README, docs/v1-checklist.md, --help or man page parts this PR changed; or "None: <why>". docs/review.md step 9. -->

## Evidence

<!-- For a change a person sees in a terminal: the GIF and the transcript link from docs/evidence/record.sh. -->
