// SPDX-License-Identifier: BSD-3-Clause
//! # Chimera — kernel-personality fusion laboratory
//!
//! Six kernel personalities (Linux, seL4, Zephyr, Redox, XNU, MINIX) fused
//! into one self-consistent image, with 28 independently toggleable concepts
//! that each apply a deterministic, observable effect to the result.
//!
//! `model` defines the vocabulary, `personalities` the compiled-in facts,
//! `concepts` the idea pool, and `fusion` the engine.  Pure host logic: no
//! allocator, no console, no architecture.

pub mod concepts;
pub mod fusion;
pub mod model;
pub mod personalities;

pub use fusion::FusionTable;
pub use model::{FusionManifest, Owner, Personality, Slot};
