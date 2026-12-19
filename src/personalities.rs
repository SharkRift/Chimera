// SPDX-License-Identifier: BSD-3-Clause
//! Compiled-in facts about six kernel personalities.
//!
//! Each contribution is a real design property, not a vibe:
//!   - Linux: monolithic, everything everywhere, most of it SMP-safe.
//!   - seL4: capability security + synchronous IPC, small trusted core.
//!   - Zephyr: deterministic threads, ISR bottom halves, tickless power.
//!   - Redox: scheme-based userspace drivers, capability file descriptors.
//!   - XNU: Mach IPC + BSD syscall personality, hybrid.
//!   - MINIX: message-passing microkernel, userspace servers.
//!
//! Class uses the same 0..3 discriminants as Malus `contract::Class`; a
//! personality may only declare a class that reflects how central the
//! subsystem is in that design.

use crate::model::{Contribution, Owner, Personality, Slot, MAX_PERSONALITIES};

use Personality::*;
use Slot::*;

const fn c(slot: Slot, class: u8, p: Personality, local: u8, smp: bool) -> Contribution {
    Contribution::new(slot, class, Owner::from_personality(p), local, smp)
}

/// Linux — the broadest contributor.  BSP-only markers are honest: several
/// drivers/subsystems in the reference image are not yet SMP-clean.
static LINUX: &[Contribution] = &[
    c(Scheduler, 3, Linux, 1, true), // CFS
    c(Ipc, 2, Linux, 2, true),       // pipes / signals / netlink
    c(Memory, 3, Linux, 3, true),    // buddy + slab + COW
    c(Storage, 2, Linux, 4, false),  // legacy block path, BSP-only here
    c(Device, 2, Linux, 5, false),   // device model not yet SMP-clean
    c(Security, 2, Linux, 6, true),  // LSM + capabilities
    c(Power, 2, Linux, 7, true),     // cpuidle / suspend
    c(Time, 3, Linux, 8, true),      // hrtimers / clocksource
    c(Debug, 2, Linux, 9, true),     // ftrace / perf
    c(Network, 3, Linux, 10, true),  // full netstack
    c(Vfs, 3, Linux, 11, true),      // VFS + page cache
    c(Syscall, 3, Linux, 12, true),  // glibc-facing ABI
];

/// seL4 — small, verified, capability-driven.  No power management and no
/// storage stack in the trusted core: those are absent, not "forgotten".
static SEL4: &[Contribution] = &[
    c(Security, 3, Sel4, 1, true),  // capability space
    c(Ipc, 3, Sel4, 2, true),       // synchronous endpoints
    c(Memory, 3, Sel4, 3, true),    // untyped / CSpace-backed
    c(Scheduler, 2, Sel4, 4, true), // simple fixed-priority
    c(Verify, 3, Sel4, 5, true),    // machine-checked proofs
    c(Debug, 1, Sel4, 6, true),     // minimal tracing
];

/// Zephyr — real-time determinism and aggressive power states.
static ZEPHYR: &[Contribution] = &[
    c(Scheduler, 3, Zephyr, 1, true), // deterministic threads
    c(Time, 3, Zephyr, 2, true),      // tickless kernel
    c(Device, 3, Zephyr, 3, true),    // devicetree drivers
    c(Power, 3, Zephyr, 4, true),     // deep sleep states
    c(Ipc, 2, Zephyr, 5, true),       // work queues
    c(Debug, 1, Zephyr, 6, true),     // minimal logging
];

/// Redox — userspace schemes make drivers ordinary programs.
static REDOX: &[Contribution] = &[
    c(Device, 3, Redox, 1, true),    // userspace schemes
    c(Storage, 2, Redox, 2, true),   // scheme-backed filesystems
    c(Security, 3, Redox, 3, true),  // capability file descriptors
    c(Ipc, 3, Redox, 4, true),       // scheme IPC
    c(Vfs, 2, Redox, 5, true),       // root scheme namespace
    c(Isolation, 3, Redox, 6, true), // scheme process isolation
];

/// XNU — Mach microkernel core with a BSD syscall personality on top.
static XNU: &[Contribution] = &[
    c(Ipc, 3, Xnu, 1, true),       // Mach messages
    c(Scheduler, 3, Xnu, 2, true), // Mach thread scheduler
    c(Memory, 3, Xnu, 3, true),    // VM map + copy-on-write
    c(Vfs, 2, Xnu, 4, true),       // VFS + vnodes
    c(Network, 3, Xnu, 5, true),   // BSD netstack
    c(Syscall, 2, Xnu, 6, true),   // BSD personality
    c(Security, 2, Xnu, 7, true),  // MAC framework
    c(Time, 2, Xnu, 8, true),      // Mach clocks
];

/// MINIX — the teaching microkernel; servers live in userspace.
static MINIX: &[Contribution] = &[
    c(Ipc, 3, Minix, 1, true),       // fixed-length messages
    c(Scheduler, 2, Minix, 2, true), // priority scheduling
    c(Memory, 2, Minix, 3, true),    // paged MMU
    c(Storage, 2, Minix, 4, false),  // FS server, BSP-only in reference
    c(Device, 2, Minix, 5, false),   // driver servers, BSP-only
    c(Syscall, 2, Minix, 6, true),   // kernel call layer
    c(Debug, 1, Minix, 7, true),
];

pub fn contributions(p: Personality) -> &'static [Contribution] {
    match p {
        Linux => LINUX,
        Sel4 => SEL4,
        Zephyr => ZEPHYR,
        Redox => REDOX,
        Xnu => XNU,
        Minix => MINIX,
    }
}

pub fn count(p: Personality) -> usize {
    contributions(p).len()
}

pub fn all() -> [&'static [Contribution]; MAX_PERSONALITIES] {
    [LINUX, SEL4, ZEPHYR, REDOX, XNU, MINIX]
}

pub fn total_contributions() -> usize {
    all().iter().map(|s| s.len()).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_personality_has_contributions() {
        for p in Personality::ALL {
            assert!(count(p) > 0, "{} has no contributions", p.name());
        }
    }

    #[test]
    fn total_is_linux12_sel4_6_zephyr6_redox6_xnu8_minix7() {
        assert_eq!(count(Linux), 12);
        assert_eq!(count(Sel4), 6);
        assert_eq!(count(Zephyr), 6);
        assert_eq!(count(Redox), 6);
        assert_eq!(count(Xnu), 8);
        assert_eq!(count(Minix), 7);
        assert_eq!(total_contributions(), 45);
    }

    #[test]
    fn no_contribution_declares_illegal_class() {
        for list in all() {
            for c in list {
                assert!(c.class <= crate::model::CLASS_MAX);
            }
        }
    }

    #[test]
    fn impl_ids_encode_owner_in_high_byte() {
        for list in all() {
            for c in list {
                assert_eq!((c.impl_id >> 8) as u8, c.owner as u8);
            }
        }
    }
}
