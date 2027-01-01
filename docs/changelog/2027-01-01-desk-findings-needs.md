# fix/desk-findings-needs

Closes `B-270101-desk-findings-needs`.

## What changed

- `needs ci` sees `playwright install` across a continued line or a double space.
- `needs check` asks uv for a pinned Python when the `python` on PATH fails `--version`.
- The README's prerequisites name prek, which `needs check --context develop` looks for on PATH.

## Tests

The continued-line case in `real_xvfb_and_playwright_install_commands_still_count`,
`a_python_on_path_that_answers_no_version_is_left_to_uv` and `render_refuses_a_non_utf8_readme` (seen to fail in CI
against a mutated `read_generated`), PR #129.
