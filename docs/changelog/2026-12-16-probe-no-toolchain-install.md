# A check installs no Rust toolchain

- Fixed: `needs check` runs its probes with `RUSTUP_AUTO_INSTALL=0`. In a repo with a `rust-toolchain.toml`, the
  `rustup --version` probe could start a toolchain install, and killing it at the timeout broke the toolchain.
