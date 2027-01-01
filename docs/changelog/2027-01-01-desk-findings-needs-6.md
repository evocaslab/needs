# claude/fill-270101-desk-findings-needs-6

Closes `B-270101-desk-findings-needs-6`.

## What changed

Landed earlier by pull request #132 (commit `22dc03d`):

- `needs check` asks uv for a pin such as `cpython-3.14` instead of reading it as "no version".
- US-4 promises only what `needs ci` compares: apt packages, Xvfb and Playwright.
- The skill allows `needs self-check`.

Corrected here: that commit pinned 0.3.0, which is not published yet. The practice page pins 0.2.0, and the skill asks
for 0.2.0 and says which commands need 0.3.0.

## Tests

`tests/test_docs_recipes.py` (the pin and the skill header), run by CI.
