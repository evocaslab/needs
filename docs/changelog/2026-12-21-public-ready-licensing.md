# Public-ready: licensing and front door (branch claude/b-261128-public-ready)

- Added `TRADEMARKS.md`, `REUSE.toml` with `LICENSES/`, and `CONTRIBUTING.md` with the DCO sign-off line.
  Documentation is declared CC BY 4.0; code stays `MIT OR Apache-2.0`.
- Added `WHY.md`; the README got a maturity line, a Quick start, "How this is built" and security links.
- `ported.rs`: the check for generated blocks must report problems before any block exists, as `test_needs.py` did.
