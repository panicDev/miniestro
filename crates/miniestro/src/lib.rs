//! Miniestro: a fast, Maestro-compatible end-to-end test runner for mobile apps.

pub mod a11y;
pub mod adb_wire;
pub mod agent;
pub mod android;
pub mod android_device;
pub mod apksim;
pub mod args;
pub mod bidi;
pub mod chrome;
pub mod classic;
pub mod device;
pub mod envfile;
pub mod firefox;
pub mod flow;
pub mod glyph;
pub mod ios;
pub mod js;
pub mod latency;
pub mod mcp;
pub mod phases;
pub mod png;
pub mod ports;
pub mod recognize;
pub mod report;
pub mod runner;
pub mod safari;
pub mod screen;
#[cfg(test)]
mod scripted;
pub mod select;
pub mod session;
pub mod sort;
pub mod testing;
pub mod web;
pub mod websocket;
pub mod workspace;
