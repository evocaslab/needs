//! The environment a probe runs in.

#![cfg(unix)]

use std::time::Duration;

use needs::host::{Host, RealHost};

#[test]
fn a_probe_never_lets_rustup_install_a_toolchain() {
    let output = RealHost.run(
        &["sh", "-c", "printf %s \"$RUSTUP_AUTO_INSTALL\""],
        Duration::from_secs(10),
    );

    assert_eq!(output.as_deref(), Some("0"));
}
