// SPDX-License-Identifier: BSD-3-Clause
//! Core vocabulary for the Chimera fusion laboratory.
//!
//! Chimera asks a sharper question than "can we merge four microkernels":
//! given six real kernel *personalities* and a large pool of independently
//! toggleable *concepts*, can we compose one self-consistent kernel image and
//! prove — from counters and gates, not prose — exactly what survived?
//!
//! Every concept has one of five effect kinds.  An effect is a deterministic
//! transformation over the fused subsystem table.  Nothing here allocates,
//! touches a console, or knows what an architecture is.

#![forbid(unsafe_code)]

/// Service-class discriminants, kept identical to Malus `contract::Class`.
pub const CLASS_BACKGROUND: u8 = 0;
pub const CLASS_UTILITY: u8 = 1;
pub const CLASS_STANDARD: u8 = 2;
pub const CLASS_INTERACTIVE: u8 = 3;
pub const CLASS_MAX: u8 = CLASS_INTERACTIVE;

pub const MAX_SLOTS: usize = 16;
pub const MAX_PERSONALITIES: usize = 6;
pub const MAX_CONCEPTS: usize = 32;

/// Kernel personalities available for fusion.  Discriminants are stable wire
/// identities and double as the deterministic tie-break rank.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
pub enum Personality {
    Linux = 0,
    Sel4 = 1,
    Zephyr = 2,
    Redox = 3,
    Xnu = 4,
    Minix = 5,
}

impl Personality {
    pub const ALL: [Self; MAX_PERSONALITIES] = [
        Self::Linux,
        Self::Sel4,
        Self::Zephyr,
        Self::Redox,
        Self::Xnu,
        Self::Minix,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Self::Linux => "linux",
            Self::Sel4 => "sel4",
            Self::Zephyr => "zephyr",
            Self::Redox => "redox",
            Self::Xnu => "xnu",
            Self::Minix => "minix",
        }
    }

    pub const fn tag(self) -> u8 {
        self as u8
    }

    pub const fn from_raw(v: u8) -> Option<Self> {
        match v {
            0 => Some(Self::Linux),
            1 => Some(Self::Sel4),
            2 => Some(Self::Zephyr),
            3 => Some(Self::Redox),
            4 => Some(Self::Xnu),
            5 => Some(Self::Minix),
            _ => None,
        }
    }
}

/// A kernel subsystem slot — the unit of dedup and the target of concepts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
pub enum Slot {
    Scheduler = 0,
    Ipc = 1,
    Memory = 2,
    Storage = 3,
    Device = 4,
    Security = 5,
    Power = 6,
    Time = 7,
    Debug = 8,
    Network = 9,
    Vfs = 10,
    Syscall = 11,
    Isolation = 12,
    Verify = 13,
    Persistence = 14,
    Observability = 15,
}

impl Slot {
    pub const ALL: [Self; MAX_SLOTS] = [
        Self::Scheduler,
        Self::Ipc,
        Self::Memory,
        Self::Storage,
        Self::Device,
        Self::Security,
        Self::Power,
        Self::Time,
        Self::Debug,
        Self::Network,
        Self::Vfs,
        Self::Syscall,
        Self::Isolation,
        Self::Verify,
        Self::Persistence,
        Self::Observability,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Self::Scheduler => "scheduler",
            Self::Ipc => "ipc",
            Self::Memory => "memory",
            Self::Storage => "storage",
            Self::Device => "device",
            Self::Security => "security",
            Self::Power => "power",
            Self::Time => "time",
            Self::Debug => "debug",
            Self::Network => "network",
            Self::Vfs => "vfs",
            Self::Syscall => "syscall",
            Self::Isolation => "isolation",
            Self::Verify => "verify",
            Self::Persistence => "persistence",
            Self::Observability => "observability",
        }
    }

    pub fn from_raw(v: u8) -> Option<Self> {
        Self::ALL.iter().copied().find(|s| *s as u8 == v)
    }
}

/// Where a fused entry came from: a personality, or an injected concept.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
pub enum Owner {
    Linux = 0,
    Sel4 = 1,
    Zephyr = 2,
    Redox = 3,
    Xnu = 4,
    Minix = 5,
    Concept = 6,
}

impl Owner {
    pub const fn from_personality(p: Personality) -> Self {
        match p {
            Personality::Linux => Self::Linux,
            Personality::Sel4 => Self::Sel4,
            Personality::Zephyr => Self::Zephyr,
            Personality::Redox => Self::Redox,
            Personality::Xnu => Self::Xnu,
            Personality::Minix => Self::Minix,
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Linux => "linux",
            Self::Sel4 => "sel4",
            Self::Zephyr => "zephyr",
            Self::Redox => "redox",
            Self::Xnu => "xnu",
            Self::Minix => "minix",
            Self::Concept => "concept",
        }
    }
}

/// One personality's claim on one slot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Contribution {
    pub slot: Slot,
    pub class: u8,
    pub owner: Owner,
    pub impl_id: u16,
    pub smp_safe: bool,
}

impl Contribution {
    pub const fn new(slot: Slot, class: u8, owner: Owner, local: u8, smp_safe: bool) -> Self {
        Self {
            slot,
            class,
            owner,
            impl_id: ((owner as u16) << 8) | local as u16,
            smp_safe,
        }
    }
}

/// The winning implementation of one slot after all effects are applied.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FusedEntry {
    pub slot: Slot,
    pub class: u8,
    pub owner: Owner,
    pub impl_id: u16,
    pub smp_safe: bool,
    /// Concept id that last touched this slot, if any.
    pub via_concept: Option<u16>,
    /// Slots this entry now serves because another was absorbed into it.
    pub absorbs: u16,
}

impl FusedEntry {
    pub const fn from_contribution(c: Contribution) -> Self {
        Self {
            slot: c.slot,
            class: c.class,
            owner: c.owner,
            impl_id: c.impl_id,
            smp_safe: c.smp_safe,
            via_concept: None,
            absorbs: 0,
        }
    }
}

/// Concept categories — used only for readable experiment output.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum ConceptCategory {
    Security = 0,
    Scheduling = 1,
    Memory = 2,
    Ipc = 3,
    Interface = 4,
    Network = 5,
    Persistence = 6,
    Observability = 7,
}

impl ConceptCategory {
    pub const fn name(self) -> &'static str {
        match self {
            Self::Security => "security",
            Self::Scheduling => "scheduling",
            Self::Memory => "memory",
            Self::Ipc => "ipc",
            Self::Interface => "interface",
            Self::Network => "network",
            Self::Persistence => "persistence",
            Self::Observability => "observability",
        }
    }
}

/// The five kinds of concept effect.  Each is a deterministic transform over
/// the fused table; `AddSlot` runs in a first phase, everything else in a
/// second phase in id order, so toggling order never changes the outcome.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effect {
    /// Introduce a subsystem no enabled personality provides.
    AddSlot {
        slot: Slot,
        class: u8,
        smp_safe: bool,
    },
    /// Raise a slot's class floor.  If the incumbent is below `to_class`, the
    /// concept itself becomes the owner at `to_class` — the class is only ever
    /// taken from a declared concept, never invented by the engine.
    Upgrade { slot: Slot, to_class: u8 },
    /// Gate: the fused image must contain `slot`, else the gate is violated.
    Require { slot: Slot },
    /// Add the SMP-safety guarantee to an existing slot (models a per-CPU
    /// lock).  No-op, counted, when the slot is not present.
    MakeSmp { slot: Slot },
    /// Fold `source` into `into`: `source` is removed and `into` records the
    /// absorption.  No-op, counted, when either side is missing.
    Absorb { source: Slot, into: Slot },
}

/// A single injectable concept.  `id` is the stable bit index.
#[derive(Clone, Copy, Debug)]
pub struct Concept {
    pub id: u16,
    pub name: &'static str,
    pub category: ConceptCategory,
    pub effect: Effect,
}

/// Result of one fusion experiment, with every rule observable.
#[derive(Clone)]
pub struct FusionManifest {
    pub entries: [Option<FusedEntry>; MAX_SLOTS],
    pub len: usize,
    pub contributed: u32,
    pub deduped: u32,
    pub pruned: u32,
    pub contract_rejects: u32,
    pub concepts_applied: u32,
    pub concepts_noop: u32,
    pub absorbed: u32,
    pub required_missing: u32,
    /// Bit mask of concept ids that actually changed the table.
    pub applied_mask: u64,
    /// Bit mask of concept ids that were enabled but had nothing to act on.
    pub noop_mask: u64,
}

impl Default for FusionManifest {
    fn default() -> Self {
        Self::new()
    }
}

impl FusionManifest {
    pub const fn new() -> Self {
        Self {
            entries: [None; MAX_SLOTS],
            len: 0,
            contributed: 0,
            deduped: 0,
            pruned: 0,
            contract_rejects: 0,
            concepts_applied: 0,
            concepts_noop: 0,
            absorbed: 0,
            required_missing: 0,
            applied_mask: 0,
            noop_mask: 0,
        }
    }

    pub fn get(&self, slot: Slot) -> Option<&FusedEntry> {
        self.entries.iter().flatten().find(|e| e.slot == slot)
    }

    pub fn class_of(&self, slot: Slot) -> Option<u8> {
        self.get(slot).map(|e| e.class)
    }

    pub fn peak_class(&self) -> u8 {
        self.entries
            .iter()
            .flatten()
            .fold(0u8, |m, e| if e.class > m { e.class } else { m })
    }

    /// Scheduler + memory is the minimum for an image that boots at all.
    pub fn is_bootable(&self) -> bool {
        self.get(Slot::Scheduler).is_some() && self.get(Slot::Memory).is_some()
    }

    pub fn smp_clean(&self) -> bool {
        self.entries.iter().flatten().all(|e| e.smp_safe)
    }

    pub fn gates_clean(&self) -> bool {
        self.required_missing == 0
    }

    pub fn applied(&self, id: u16) -> bool {
        self.applied_mask & (1u64 << id) != 0
    }

    pub fn noop(&self, id: u16) -> bool {
        self.noop_mask & (1u64 << id) != 0
    }

    /// Recompute `len` from the table — always call before handing out a
    /// manifest after effects have removed entries.
    pub fn recount(&mut self) {
        self.len = self.entries.iter().filter(|e| e.is_some()).count();
    }
}
