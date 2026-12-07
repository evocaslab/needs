# Releasing

A release is a `v*` tag on a commit of `main`. `.github/workflows/release.yml` then runs the gate, builds the wheels
and the sdist, writes `SHA256SUMS` and the build-provenance attestations, publishes `evocaslab-needs-core` and
`evocaslab-needs` to crates.io, publishes `evocaslab-needs` to PyPI and creates the GitHub release. No token is stored
(OIDC trusted publishing on both registries), except the one first-release token below. A re-run of the workflow is
safe: a version already on crates.io or PyPI is skipped and the GitHub release is updated in place.

Practice: [HQ releases-and-versions](https://github.com/evocaslab/hq/blob/main/practices/releases-and-versions.md).
Nothing in this repo publishes by itself: the workflow starts only when you push a tag.

## One-time setup (maintainer, before the first tag)

### 1. GitHub environments

In the repo `evocaslab/needs`: Settings, Environments, create `crates-io` and `pypi`. Add yourself as a required
reviewer on both (each publish job then waits for your approval), and restrict deployment to tags `v*`.
Or with `gh`:

```bash
gh api -X PUT repos/evocaslab/needs/environments/crates-io
gh api -X PUT repos/evocaslab/needs/environments/pypi
```

**Done when.** `gh api repos/evocaslab/needs/environments --jq '.environments[].name'` prints `crates-io` and `pypi`.

### 2. PyPI: a pending trusted publisher (the project does not exist yet)

On https://pypi.org/manage/account/publishing/ ("Add a new pending publisher", GitHub tab):

| Field | Value |
| --- | --- |
| PyPI project name | `evocaslab-needs` |
| Owner | `evocaslab` |
| Repository name | `needs` |
| Workflow name | `release.yml` |
| Environment name | `pypi` |

The first successful publish creates the project and turns the pending publisher into a normal one.

**Done when.** the page lists the pending publisher for `evocaslab-needs`.

### 3. crates.io: the first release needs a token, later ones do not

crates.io trusted publishing can only be added to a crate that already exists, so v0.1.0 of both crates needs an API
token once. Pick one:

- **A. Secret for the first tag (default).** On https://crates.io/settings/tokens create a token named
  `needs-first-release` with scopes `publish-new` and `publish-update`, crate patterns `evocaslab-needs*`, expiry
  7 days. Store it as an environment secret of `crates-io`:

  ```bash
  gh secret set CARGO_REGISTRY_TOKEN --env crates-io --repo evocaslab/needs
  ```

  The workflow uses it only while the secret exists. After v0.1.0 is out, do step 4 and delete it:

  ```bash
  gh secret delete CARGO_REGISTRY_TOKEN --env crates-io --repo evocaslab/needs
  ```

- **B. Publish v0.1.0 by hand once,** from a clean checkout of the tagged commit (`cargo login` first):

  ```bash
  cargo publish --locked -p evocaslab-needs-core
  cargo publish --locked -p evocaslab-needs
  ```

  The workflow skips both (already on crates.io) and publishes only to PyPI.

**Done when.** (A) `gh secret list --env crates-io --repo evocaslab/needs` shows `CARGO_REGISTRY_TOKEN`; (B) both crates
are visible on crates.io.

### 4. crates.io: trusted publishers (once both crates exist)

For each crate, https://crates.io/crates/evocaslab-needs-core/settings and
https://crates.io/crates/evocaslab-needs/settings, Trusted Publishing, Add:

| Field | Value |
| --- | --- |
| Repository owner | `evocaslab` |
| Repository name | `needs` |
| Workflow filename | `release.yml` |
| Environment | `crates-io` |

Optionally tick "Enforce Trusted Publishing" so tokens stop working for these crates. From the second release on the
workflow authenticates with OIDC (`rust-lang/crates-io-auth-action`).

**Done when.** both crates list the publisher, and (route A) the secret is deleted.

### 5. Checks before the first tag

```bash
git switch main && git pull --ff-only
just release-check
just release-dry-run v0.1.0
```

**Done when.** `release-check` prints `ok` and `release-dry-run` ends with `wheel and sdist of 0.1.0 build`. The dry run
does not publish `evocaslab-needs` (it needs `evocaslab-needs-core` on crates.io first): the workflow does that.

## Each release

1. On a branch: bump `[workspace.package] version` and the `version` of the `needs_core` line in the root `Cargo.toml`
   (same number), run `cargo update -p evocaslab-needs-core -p evocaslab-needs --offline` (refreshes `Cargo.lock`),
   add the entry in `docs/changelog/`, land it by the usual flow. Work branches never bump the version.
2. On the landed `main`:

   ```bash
   git switch main && git pull --ff-only
   just release-check
   just release-versions
   just release-dry-run
   ```

3. Tag and push (the tag must equal `v<version>`; the workflow fails otherwise):

   ```bash
   git tag -a v0.1.0 -m "needs v0.1.0"
   git push origin v0.1.0
   ```

4. Watch the run: `gh run watch --repo evocaslab/needs`. The two publish jobs wait for your approval on their
   environments. Do not push the tag again after a failure: re-run the failed jobs
   (`gh run rerun <run-id> --failed --repo evocaslab/needs`); finished publishes are skipped.
5. Check: `cargo install --locked evocaslab-needs`, `pipx install evocaslab-needs`, `needs --version`, and
   `gh attestation verify <wheel> --repo evocaslab/needs` on a release file.

## What the workflow does

| Job | Does |
| --- | --- |
| `verify` | `versions.sh` (tag = every package version), tagged commit is on `main`, fmt, clippy, tests, cargo-deny, `cargo publish --dry-run` of the core |
| `wheels` | maturin wheels: Linux x86_64 and aarch64 (manylinux), musl x86_64 and aarch64, macOS x86_64 and arm64, Windows x86_64 |
| `sdist` | the source distribution |
| `attest` | `SHA256SUMS` and a build-provenance attestation for every artifact |
| `publish-crates` | `evocaslab-needs-core`, then `evocaslab-needs`, each skipped when its version is on crates.io (environment `crates-io`) |
| `publish-pypi` | wheels and sdist by trusted publishing, `skip-existing` (environment `pypi`) |
| `github-release` | release for the tag with the artifacts and `SHA256SUMS` (created, or files replaced on a re-run) |

Every job runs on a GitHub-hosted runner (as `ci.yml`); the aarch64 and musl wheels build in Docker containers
(maturin-action), which those runners provide.

## Rollback

A published version cannot be replaced. A bad release is yanked (`cargo yank --version X.Y.Z evocaslab-needs`; on PyPI
"Yank" on the release page) and fixed by the next patch version.
