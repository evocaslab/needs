# Synthetic golden cases (branch chore/synthetic-golden)

Request R-2612070947-852a.

- `tests/golden` now holds 11 synthetic `sample-*` cases in place of the earlier fixtures; their `.out` files are
  written by needs.py 1.1.0 and the binary matches all 33 byte for byte. The cases add the failure outputs (lint,
  ci mismatches, stale and missing blocks, exit 2) and hardware needs.
- `scripts/golden/fixtures.py` only rewrites the `.out` files of those cases; it cannot copy a repository.
- A `provenance` test fails on an unlisted golden folder or an input file without the "Synthetic fixture" line.
- Docs and comments no longer refer to other projects' files; a wrong project name in the artwork notice is fixed.
