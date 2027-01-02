//! `needs-core`: the pure side of `needs` (HQ practices/needs-by-context.md).
//!
//! No IO and no process calls: functions take text that was already read and return values. The output is
//! byte-equal to what HQ's `scripts/repos/needs.py` 1.1.0 (since removed) printed, so [`py`] carries Python's text rules and [`yaml`] loads
//! YAML with the scalar types of PyYAML (YAML 1.1).

pub mod ci;
pub mod model;
pub mod pin;
pub mod py;
pub mod record;
pub mod render;
pub mod report;
pub mod yaml;
