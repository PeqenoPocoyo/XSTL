//! xstl — Xbox Series X|S → Windows compatibility layer.
//!
//! See `docs/specs/2026-11-20-xstl-design.md` for the design.

// Function → address casts are the whole point of an import resolver.
#![allow(function_casts_as_integer)]

#[macro_use]
pub mod log;
pub mod manifest;
pub(crate) mod cli;
pub mod config;
pub mod cpu_detect;
pub mod discord;
pub mod disasm;
pub mod eh;
pub mod gpu;
pub mod hle;
pub mod hooks;
pub mod host;
pub mod insn;
pub mod inspect;
pub mod launcher;
pub mod loader;
pub mod modules;
pub mod performance;
pub mod pe;
pub mod preflight;
pub mod report;
pub mod resolver;
pub mod rpf;
mod rpf_probe;
pub mod shaders;
pub mod audio;
pub mod graphics;
pub mod ui;
pub mod upscaling;
#[cfg(test)]
mod source_hash;
pub mod state;
pub mod stubs;
pub mod tls;
pub mod util;
pub mod vfs;
pub mod vfs_hooks;
