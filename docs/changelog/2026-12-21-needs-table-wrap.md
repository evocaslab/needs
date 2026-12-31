# needs table: long lists wrap (`claude/fill-261216-needs-table-wrap`)

Closes `B-261216-needs-table-long-lists-wrap`.

- `Need::display_label()` joins packages, hosts and names with ", " and is used only in the two table cells of
  `needs render`; `label()` (check output, error names, JSON) is unchanged. A code span with spaces wraps in the
  GitHub and web renderers, so a five-host network row no longer needs a horizontal scrollbar.
- Generated output changes: the `sample-rust-cli` golden README and this repo's `docs/needs.md` and README table are
  re-rendered. No Python parity script exists in HQ any more (only `needs.template.yaml`), so none changed.
- Tests: unit test `display_label_spaces_lists_and_label_does_not`; golden fixtures byte-equal.
