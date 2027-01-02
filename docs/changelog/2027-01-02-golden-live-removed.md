# claude/fill-270102-needs-golden-recipes-call-removed-needs-py

Closes `B-270102-needs-golden-recipes-call-removed-needs-py`.

## What changed

HQ removed `scripts/repos/needs.py`, so the comparison with it could no longer run. Removed: `just q-golden-live`,
`just q-golden-bless`, `scripts/golden/fixtures.py` and the `live` test in `crates/needs/tests/golden.rs`.

## Tests

The `fixtures` and `provenance` tests and the stored `tests/golden/` cases are unchanged. The `.out` files are now
edited by hand.
