//! `needs`: check this machine against a repo's `needs.yaml`, lint it, render its generated blocks, compare CI.
//!
//! The IO side of the tool; the parsing, lint and rendering live in `needs_core`. A port of HQ's
//! `scripts/repos/needs.py` 1.1.0 (since removed from HQ) with byte-equal output (the golden test checks its
//! stored output).

pub mod check;
pub mod cli;
pub mod host;
pub mod repo;
