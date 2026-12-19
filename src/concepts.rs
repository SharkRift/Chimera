// SPDX-License-Identifier: BSD-3-Clause
//! The concept pool — 28 independently toggleable kernel ideas.
//!
//! This is the heart of "throw lots of new concepts into the fusion".  A
//! concept is not a label: it carries one deterministic effect over the fused
//! subsystem table, plus a category for readable output.  Enable any subset
//! (a u64 mask) and the engine applies them in two phases so the result never
//! depends on the order you toggled things.

use crate::model::{Concept, ConceptCategory, Effect, Slot, MAX_CONCEPTS};

const fn k(id: u16, name: &'static str, category: ConceptCategory, effect: Effect) -> Concept {
    Concept {
        id,
        name,
        category,
        effect,
    }
}

/// All 29 concepts.  ids are dense and stable — bit `id` in a u64 mask.
pub static CONCEPTS: [Concept; 29] = [
    // ---- subsystem-introducing (AddSlot) ----
    k(
        0,
        "net-stack",
        ConceptCategory::Network,
        Effect::AddSlot {
            slot: Slot::Network,
            class: 2,
            smp_safe: true,
        },
    ),
    k(
        1,
        "syscall-abi",
        ConceptCategory::Interface,
        Effect::AddSlot {
            slot: Slot::Syscall,
            class: 2,
            smp_safe: true,
        },
    ),
    k(
        2,
        "vfs-layer",
        ConceptCategory::Interface,
        Effect::AddSlot {
            slot: Slot::Vfs,
            class: 2,
            smp_safe: false,
        },
    ),
    k(
        3,
        "isolation-domains",
        ConceptCategory::Security,
        Effect::AddSlot {
            slot: Slot::Isolation,
            class: 3,
            smp_safe: true,
        },
    ),
    k(
        4,
        "formal-verifier",
        ConceptCategory::Security,
        Effect::AddSlot {
            slot: Slot::Verify,
            class: 3,
            smp_safe: true,
        },
    ),
    k(
        5,
        "crash-checkpoint",
        ConceptCategory::Persistence,
        Effect::AddSlot {
            slot: Slot::Persistence,
            class: 2,
            smp_safe: true,
        },
    ),
    k(
        6,
        "trace-buffer",
        ConceptCategory::Observability,
        Effect::AddSlot {
            slot: Slot::Observability,
            class: 1,
            smp_safe: true,
        },
    ),
    // ---- class-floor upgrades ----
    k(
        7,
        "qos-scheduler",
        ConceptCategory::Scheduling,
        Effect::Upgrade {
            slot: Slot::Scheduler,
            to_class: 3,
        },
    ),
    k(
        8,
        "capability-security",
        ConceptCategory::Security,
        Effect::Upgrade {
            slot: Slot::Security,
            to_class: 3,
        },
    ),
    k(
        9,
        "cow-memory",
        ConceptCategory::Memory,
        Effect::Upgrade {
            slot: Slot::Memory,
            to_class: 3,
        },
    ),
    k(
        10,
        "endpoint-ipc",
        ConceptCategory::Ipc,
        Effect::Upgrade {
            slot: Slot::Ipc,
            to_class: 3,
        },
    ),
    k(
        11,
        "tickless-power",
        ConceptCategory::Scheduling,
        Effect::Upgrade {
            slot: Slot::Power,
            to_class: 3,
        },
    ),
    k(
        12,
        "apic-timer",
        ConceptCategory::Scheduling,
        Effect::Upgrade {
            slot: Slot::Time,
            to_class: 3,
        },
    ),
    k(
        13,
        "virtio-storage",
        ConceptCategory::Persistence,
        Effect::Upgrade {
            slot: Slot::Storage,
            to_class: 3,
        },
    ),
    k(
        14,
        "devicetree-drivers",
        ConceptCategory::Interface,
        Effect::Upgrade {
            slot: Slot::Device,
            to_class: 3,
        },
    ),
    k(
        15,
        "zero-copy-net",
        ConceptCategory::Network,
        Effect::Upgrade {
            slot: Slot::Network,
            to_class: 3,
        },
    ),
    k(
        16,
        "posix-syscalls",
        ConceptCategory::Interface,
        Effect::Upgrade {
            slot: Slot::Syscall,
            to_class: 3,
        },
    ),
    k(
        17,
        "journaling",
        ConceptCategory::Persistence,
        Effect::Upgrade {
            slot: Slot::Persistence,
            to_class: 3,
        },
    ),
    k(
        18,
        "deterministic-replay",
        ConceptCategory::Observability,
        Effect::Upgrade {
            slot: Slot::Observability,
            to_class: 3,
        },
    ),
    // ---- gates (requirements) ----
    k(
        19,
        "verified-kernel",
        ConceptCategory::Security,
        Effect::Require { slot: Slot::Verify },
    ),
    k(
        20,
        "demand-paging",
        ConceptCategory::Memory,
        Effect::Require { slot: Slot::Memory },
    ),
    k(
        21,
        "networking-required",
        ConceptCategory::Network,
        Effect::Require {
            slot: Slot::Network,
        },
    ),
    k(
        22,
        "persistence-required",
        ConceptCategory::Persistence,
        Effect::Require {
            slot: Slot::Persistence,
        },
    ),
    k(
        23,
        "compat-required",
        ConceptCategory::Interface,
        Effect::Require {
            slot: Slot::Syscall,
        },
    ),
    // ---- SMP safety ----
    k(
        24,
        "percpu-locks",
        ConceptCategory::Scheduling,
        Effect::MakeSmp {
            slot: Slot::Storage,
        },
    ),
    k(
        25,
        "smp-net-queues",
        ConceptCategory::Network,
        Effect::MakeSmp {
            slot: Slot::Network,
        },
    ),
    // ---- absorption (subsystem folded into another) ----
    k(
        26,
        "scheme-drivers",
        ConceptCategory::Ipc,
        Effect::Absorb {
            source: Slot::Device,
            into: Slot::Vfs,
        },
    ),
    k(
        27,
        "domain-fold",
        ConceptCategory::Security,
        Effect::Absorb {
            source: Slot::Isolation,
            into: Slot::Security,
        },
    ),
    // Closes the "device SMP dead corner" exposed by the six-way experiment:
    // Linux and MINIX both ship a BSP-only device tree and no earlier concept
    // could make it safe. Driver domains put each device behind its own lock.
    k(
        28,
        "smp-driver-domains",
        ConceptCategory::Scheduling,
        Effect::MakeSmp { slot: Slot::Device },
    ),
];

pub fn all() -> &'static [Concept; 29] {
    &CONCEPTS
}

pub fn count() -> usize {
    CONCEPTS.len()
}

pub fn get(id: u16) -> Option<&'static Concept> {
    CONCEPTS.get(id as usize)
}

pub fn name(id: u16) -> &'static str {
    get(id).map(|c| c.name).unwrap_or("?")
}

pub fn mask_all() -> u64 {
    let mut m = 0u64;
    for c in CONCEPTS.iter() {
        m |= 1u64 << c.id;
    }
    m
}

pub fn mask_none() -> u64 {
    0
}

/// Every `AddSlot` concept — handy for experiments that want a fully
/// populated table before applying upgrades/gates.
pub fn mask_add_slots() -> u64 {
    let mut m = 0u64;
    for c in CONCEPTS.iter() {
        if matches!(c.effect, Effect::AddSlot { .. }) {
            m |= 1u64 << c.id;
        }
    }
    m
}

pub fn assert_invariants() {
    assert!(
        CONCEPTS.len() <= MAX_CONCEPTS,
        "too many concepts for u64 mask"
    );
    let mut seen = [false; MAX_CONCEPTS];
    for (i, c) in CONCEPTS.iter().enumerate() {
        assert_eq!(c.id as usize, i, "concept ids must be dense and ordered");
        assert!(!seen[c.id as usize], "duplicate concept id {}", c.id);
        seen[c.id as usize] = true;
        match c.effect {
            Effect::Upgrade { to_class, .. } => assert!(
                to_class <= crate::model::CLASS_MAX,
                "concept {} invents a class",
                c.name
            ),
            Effect::AddSlot { class, .. } => assert!(
                class <= crate::model::CLASS_MAX,
                "concept {} invents a class",
                c.name
            ),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn concept_table_is_well_formed() {
        assert_invariants();
        assert_eq!(count(), 29);
    }

    #[test]
    fn five_effect_kinds_all_present() {
        let mut add = 0;
        let mut up = 0;
        let mut req = 0;
        let mut smp = 0;
        let mut absorb = 0;
        for c in CONCEPTS.iter() {
            match c.effect {
                Effect::AddSlot { .. } => add += 1,
                Effect::Upgrade { .. } => up += 1,
                Effect::Require { .. } => req += 1,
                Effect::MakeSmp { .. } => smp += 1,
                Effect::Absorb { .. } => absorb += 1,
            }
        }
        assert_eq!((add, up, req, smp, absorb), (7, 12, 5, 3, 2));
    }

    #[test]
    fn masks_are_stable() {
        assert_eq!(mask_none(), 0);
        assert_eq!(get(0).unwrap().name, "net-stack");
        assert_eq!(get(27).unwrap().name, "domain-fold");
        assert_eq!(get(28).unwrap().name, "smp-driver-domains");
        assert!(get(29).is_none());
        assert_eq!(mask_add_slots().count_ones(), 7);
        assert_eq!(mask_all().count_ones(), 29);
    }
}
