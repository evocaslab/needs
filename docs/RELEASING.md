# Releasing

A release is a `v*` tag on a commit of `main`. `.github/workflows/release.yml` then runs the gate, builds the wheels
and the sdist, writes `SHA256SUMS` and the build-provenance attestations, publishes `evocaslab-needs-core` and
`evocaslab-needs` to crates.io, publishes `evocaslab-needs` to PyPI and creates the GitHub release, with no manual
approval step. No token is stored (OIDC trusted publishing on both registries), except the one first-release token
below. A re-run of the workflow is safe: a version already on crates.io or PyPI is skipped and the GitHub release is
updated in place. One exception: if only `evocaslab-needs-core` got onto crates.io, a re-run within 7 days cannot
publish `evocaslab-needs` (the publish-age cooldown in `.cargo/config.toml`); release the next patch instead.

Both crates go out in one `cargo publish -p evocaslab-needs-core -p evocaslab-needs` call for the same reason: cargo
then takes the sibling from the workspace, not from a registry version it must hold back.

Practice: [HQ releases-and-versions](https://github.com/evocaslab/hq/blob/main/practices/releases-and-versions.md).
Nothing publishes from a branch or from `main`: the workflow starts only when a `v*` tag is pushed.

## One-time setup (before the first tag)

### 1. GitHub environments

`crates-io` and `pypi`, deployment restricted to tags `v*`, no required reviewers. They must exist before step 3:
`gh secret set --env` answers HTTP 404 on a missing environment.

```bash
gh api -X PUT repos/evocaslab/needs/environments/crates-io -F "deployment_branch_policy[protected_branches]=false" -F "deployment_branch_policy[custom_branch_policies]=true"
gh api -X POST repos/evocaslab/needs/environments/crates-io/deployment-branch-policies -f "name=v*" -f type=tag
gh api -X PUT repos/evocaslab/needs/environments/pypi -F "deployment_branch_policy[protected_branches]=false" -F "deployment_branch_policy[custom_branch_policies]=true"
gh api -X POST repos/evocaslab/needs/environments/pypi/deployment-branch-policies -f "name=v*" -f type=tag
```

**Done when.** `gh api repos/evocaslab/needs/environments --jq '.environments[].name'` prints `crates-io` and `pypi`.

### 2. PyPI: a pending trusted publisher (while the project does not exist)

On <https://pypi.org/manage/account/publishing/> ("Add a new pending publisher", GitHub tab):

| Field | Value |
| --- | --- |
| PyPI project name | `evocaslab-needs` |
| Owner | `evocaslab` |
| Repository name | `needs` |
| Workflow name | `release.yml` |
| Environment name | `pypi` |

The first successful publish creates the project and turns the pending publisher into a normal one.

### 3. crates.io: the first release needs a token, later ones do not

crates.io trusted publishing can only be added to a crate that already exists. On
<https://crates.io/settings/tokens> create a token named `needs-first-release` with scopes `publish-new` and
`publish-update`, crate pattern `evocaslab-needs*`, expiry 7 days, and store it (maintainer only):

```bash
gh secret set CARGO_REGISTRY_TOKEN --env crates-io --repo evocaslab/needs
```

The workflow uses it only while the secret exists (a repository secret of the same name works too).

## After the first published release (0.1.2): trusted publishing for crates.io, then delete the token (maintainer)

1. For each crate, <https://crates.io/crates/evocaslab-needs-core/settings> and
   <https://crates.io/crates/evocaslab-needs/settings>, Trusted Publishing, Add:

   | Field | Value |
   | --- | --- |
   | Repository owner | `evocaslab` |
   | Repository name | `needs` |
   | Workflow filename | `release.yml` |
   | Environment | `crates-io` |

   Optionally tick "Require trusted publishing for all new versions" so tokens stop working for these crates.

2. Delete the GitHub secret. Use the first command if it was set with `--env`, the second if it is a repository secret:

   ```bash
   gh secret delete CARGO_REGISTRY_TOKEN --env crates-io --repo evocaslab/needs
   ```

   ```bash
   gh secret delete CARGO_REGISTRY_TOKEN --repo evocaslab/needs
   ```

3. On <https://crates.io/settings/tokens> revoke `needs-first-release`.

**Done when.** both crates list the publisher, `gh secret list` shows no `CARGO_REGISTRY_TOKEN` (repository and
`--env crates-io`) and the token is gone from crates.io. From then on the workflow authenticates with OIDC
(`rust-lang/crates-io-auth-action`).

## Each release

1. On a branch: bump `[workspace.package] version` and the `version` of the `needs_core` line in the root `Cargo.toml`
   (same number), run `cargo update -p evocaslab-needs-core -p evocaslab-needs --offline` (refreshes `Cargo.lock`),
   date the entry in `CHANGELOG.md`, add the one in `docs/changelog/`, rewrite `README.registry.md` (`dossier registry
   --write`, the command at the `dossier` hook in `.pre-commit-config.yaml`), land it by the usual flow.
2. On the landed `main`, with `ci` green, run the checks, dry run and create the local annotated tag (here for 0.1.2;
   needs a recorded `just q-check` pass, or run `just release` first):

   ```bash
   git switch main && git pull --ff-only
   just release-tag 0.1.2
   ```

   `just release-tag <version>` runs `release-check`, `release-versions`, the recorded-pass check, the `CHANGELOG.md`
   section check and `release-dry-run`, then creates the annotated tag `v<version>` locally. It needs `maturin` or
   `uvx` on PATH.

3. Push the tag (the maintainer's step; the tag must equal `v<version>`, and the workflow fails otherwise):

   ```bash
   git push origin v0.1.2
   ```

4. Watch the run: `gh run watch --repo evocaslab/needs`. Do not push the tag again after a failure: re-run the failed
   jobs (`gh run rerun <run-id> --failed --repo evocaslab/needs`); finished publishes are skipped.
5. Check: `cargo install --locked evocaslab-needs`, `pipx install evocaslab-needs`, `needs --version`, and
   `gh attestation verify <wheel> --repo evocaslab/needs` on a release file.

## What the workflow does

| Job | Does |
| --- | --- |
| `verify` | `versions.sh` (tag = every package version), tagged commit is on `main`, fmt, clippy, tests, cargo-deny, `cargo publish --dry-run` of both crates (it builds the packaged crates), `dossier registry --live` (the links of `README.registry.md` answer) |
| `wheels` | maturin wheels: Linux x86_64 and aarch64 (manylinux), musl x86_64 and aarch64, macOS x86_64 and arm64, Windows x86_64 |
| `sdist` | the source distribution |
| `attest` | `SHA256SUMS` and a build-provenance attestation for every artifact |
| `macos` | the macOS tests (`nightly-macos.yml`); `publish-crates` waits for them. No runner: rerun the failed jobs |
| `publish-crates` | `evocaslab-needs-core` and `evocaslab-needs` in one cargo call, each skipped when its version is on crates.io (environment `crates-io`); it uploads with `--no-verify`, so nothing is compiled next to the token |
| `publish-pypi` | wheels and sdist by trusted publishing, `skip-existing` (environment `pypi`) |
| `github-release` | release for the tag with the artifacts and `SHA256SUMS` (created, or files replaced on a re-run) |

Every job runs on a GitHub-hosted runner (as `ci.yml`); the aarch64 and musl wheels build in Docker containers
(maturin-action), which those runners provide.

The macOS wheels are built on Linux (`maturin build --zig`, with maturin and Zig pinned by hash in
`.github/zigbuild/requirements.txt`), so a release does not wait for a hosted macOS runner to build. No linked crate
needs the Apple SDK; one that does fails at the link step and needs a macOS runner again. The binary is not started in
that job: the arm64 one is checked for its code signature.

No standalone CLI archives from the shared release kit (`rust-cli-release` of `evocaslab/.github`), so no
`cargo binstall` line either: in a trial on 2026-12-20 its cross-build from Linux failed for both macOS targets (the zig
linker segfaulted, `ziglang` 0.14.1 and, for x86_64, 0.15.2; `needs` links `aws-lc-sys`). The wheels on the release carry
the binary. `ziglang` 0.16.0 links `aws-lc-sys` for both targets (2026-12-29, the wheels above), so the kit can be
tried again once it uses that zig.

## Rollback

A published version cannot be replaced. A bad release is yanked (`cargo yank --version X.Y.Z evocaslab-needs`; on PyPI
"Yank" on the release page) and fixed by the next patch version.
