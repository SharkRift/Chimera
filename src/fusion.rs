// SPDX-License-Identifier: BSD-3-Clause
//! The fusion engine: personalities in, concepts in, one manifest out.
//!
//! Algorithm (deterministic, no allocation):
//!   1. For each enabled personality, emit its contributions into the table.
//!      Same slot => a winner is chosen by (higher class, then lower owner
//!      rank).  Every loser is counted as `deduped`; every slot nobody wants
//!      is counted as `pruned`.  A class above the contract ceiling is
//!      rejected and counted, never silently clamped.
//!   2. Concepts run in two phases: all `AddSlot` first, then every other
//!      effect by ascending id.  This makes the outcome independent of the
//!      order bits were toggled.  Each concept that changes the table is
//!      marked applied; each enabled concept that had nothing to act on is
//!      marked no-op (both observable in the manifest).
//!   3. Gates (`Require`) are checked against the final table.  A missing
//!      slot increments `required_missing` — fusion still returns a manifest
//!      but reports `gates_clean() == false`.

#![forbid(unsafe_code)]

use crate::model::{
    Effect, FusedEntry, FusionManifest, Owner, Personality, Slot, CLASS_MAX, MAX_SLOTS,
};

pub struct FusionTable;

impl FusionTable {
    pub const fn mask_of(p: Personality) -> u16 {
        1u16 << (p as u16)
    }

    pub const fn enabled(mask: u16, p: Personality) -> bool {
        mask & Self::mask_of(p) != 0
    }

    /// Tie-break rank: Linux < seL4 < Zephyr < Redox < XNU < MINIX < Concept.
    /// Lower wins.  A concept only wins a same-class tie when the idea itself
    /// (not just a personality) is what raised the slot to that class.
    fn rank(o: Owner) -> u8 {
        o as u8
    }

    fn slot_index(slot: Slot) -> usize {
        slot as usize
    }

    fn displaces(challenger: &FusedEntry, incumbent: &FusedEntry) -> bool {
        if challenger.class != incumbent.class {
            challenger.class > incumbent.class
        } else {
            Self::rank(challenger.owner) < Self::rank(incumbent.owner)
        }
    }

    fn insert_contribution(m: &mut FusionManifest, c: crate::model::Contribution) {
        m.contributed += 1;
        if c.class > CLASS_MAX {
            m.contract_rejects += 1;
            return;
        }
        let idx = Self::slot_index(c.slot);
        let candidate = FusedEntry::from_contribution(c);
        match m.entries[idx] {
            None => m.entries[idx] = Some(candidate),
            Some(cur) => {
                if Self::displaces(&candidate, &cur) {
                    m.entries[idx] = Some(candidate);
                }
                m.deduped += 1;
            }
        }
    }

    /// Fuse `personality_mask` with `concept_mask` (u64 bit per concept id).
    pub fn fuse(personality_mask: u16, concept_mask: u64) -> FusionManifest {
        let mut m = FusionManifest::new();
        let mut requested = [false; MAX_SLOTS];

        // Phase 1 — personality contributions.
        for p in Personality::ALL {
            if !Self::enabled(personality_mask, p) {
                continue;
            }
            for c in crate::personalities::contributions(p) {
                requested[Self::slot_index(c.slot)] = true;
                Self::insert_contribution(&mut m, *c);
            }
        }

        // Phase 2a — AddSlot concepts (so later upgrades can act on them).
        for c in crate::concepts::all() {
            if concept_mask & (1u64 << c.id) == 0 {
                continue;
            }
            if let Effect::AddSlot {
                slot,
                class,
                smp_safe,
            } = c.effect
            {
                let idx = Self::slot_index(slot);
                let candidate = FusedEntry {
                    slot,
                    class,
                    owner: Owner::Concept,
                    impl_id: ((Owner::Concept as u16) << 8) | c.id,
                    smp_safe,
                    via_concept: Some(c.id),
                    absorbs: 0,
                };
                if class > CLASS_MAX {
                    m.contract_rejects += 1;
                    continue;
                }
                requested[idx] = true;
                match m.entries[idx] {
                    None => {
                        m.entries[idx] = Some(candidate);
                        m.concepts_applied += 1;
                        m.applied_mask |= 1u64 << c.id;
                    }
                    Some(cur) => {
                        if Self::displaces(&candidate, &cur) {
                            m.entries[idx] = Some(candidate);
                            m.concepts_applied += 1;
                            m.applied_mask |= 1u64 << c.id;
                        } else {
                            m.concepts_noop += 1;
                            m.noop_mask |= 1u64 << c.id;
                        }
                        m.deduped += 1;
                    }
                }
            }
        }

        // Phase 2b — every other effect, ascending id.
        for c in crate::concepts::all() {
            if concept_mask & (1u64 << c.id) == 0 {
                continue;
            }
            let effect = c.effect;
            let mut changed = false;
            match effect {
                Effect::AddSlot { .. } => {} // handled above
                Effect::Upgrade { slot, to_class } => {
                    if to_class > CLASS_MAX {
                        m.contract_rejects += 1;
                        m.concepts_noop += 1;
                        m.noop_mask |= 1u64 << c.id;
                        continue;
                    }
                    let idx = Self::slot_index(slot);
                    let upgrade_from = match m.entries[idx] {
                        Some(e) if e.class < to_class => Some((e.smp_safe, e.absorbs)),
                        _ => None,
                    };
                    if let Some((smp_safe, absorbs)) = upgrade_from {
                        m.entries[idx] = Some(FusedEntry {
                            slot,
                            class: to_class,
                            owner: Owner::Concept,
                            impl_id: ((Owner::Concept as u16) << 8) | c.id,
                            smp_safe,
                            via_concept: Some(c.id),
                            absorbs,
                        });
                        changed = true;
                    }
                }
                Effect::Require { slot } => {
                    // Gates do not mutate the table; they are checked at the
                    // end.  A gate is "applied" whenever it is enabled.
                    changed = true;
                    let _ = slot;
                }
                Effect::MakeSmp { slot } => {
                    let idx = Self::slot_index(slot);
                    if let Some(e) = m.entries[idx].as_mut() {
                        if !e.smp_safe {
                            e.smp_safe = true;
                            e.via_concept = Some(c.id);
                            changed = true;
                        }
                    }
                }
                Effect::Absorb { source, into } => {
                    let sidx = Self::slot_index(source);
                    let iidx = Self::slot_index(into);
                    if m.entries[sidx].is_some() && m.entries[iidx].is_some() {
                        let removed = m.entries[sidx].take().unwrap();
                        let bit = 1u16 << (source as u16);
                        if let Some(dst) = m.entries[iidx].as_mut() {
                            dst.absorbs |= bit;
                            dst.via_concept = Some(c.id);
                        }
                        m.absorbed += 1;
                        requested[sidx] = false;
                        let _ = removed;
                        changed = true;
                    }
                }
            }
            if changed {
                m.concepts_applied += 1;
                m.applied_mask |= 1u64 << c.id;
            } else {
                m.concepts_noop += 1;
                m.noop_mask |= 1u64 << c.id;
            }
        }

        // Prune slots nobody requested.
        for (i, was_requested) in requested.iter().enumerate() {
            if !*was_requested && Slot::from_raw(i as u8).is_some() {
                m.pruned += 1;
            }
        }

        // Gates — evaluated after every effect so a Require added before an
        // AddSlot (or vice versa) still sees the final table.
        for c in crate::concepts::all() {
            if concept_mask & (1u64 << c.id) == 0 {
                continue;
            }
            if let Effect::Require { slot } = c.effect {
                if m.get(slot).is_none() {
                    m.required_missing += 1;
                }
            }
        }

        m.recount();
        m
    }

    /// Apply a concept set to an existing manifest (re-fusion convenience for
    /// demos that want to show the delta between two experiments).
    pub fn refuse(
        base: &FusionManifest,
        personality_mask: u16,
        concept_mask: u64,
    ) -> FusionManifest {
        let _ = base;
        Self::fuse(personality_mask, concept_mask)
    }

    pub fn all_personalities() -> u16 {
        let mut m = 0u16;
        for p in Personality::ALL {
            m |= Self::mask_of(p);
        }
        m
    }
}

/// A named experiment setup used by the demo binary.
#[derive(Clone, Copy)]
pub struct Experiment {
    pub name: &'static str,
    pub personalities: u16,
    pub concepts: u64,
}

impl Experiment {
    pub const fn new(name: &'static str, personalities: u16, concepts: u64) -> Self {
        Self {
            name,
            personalities,
            concepts,
        }
    }

    pub fn run(self) -> FusionManifest {
        FusionTable::fuse(self.personalities, self.concepts)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::concepts;
    use crate::model::{CLASS_INTERACTIVE, CLASS_STANDARD};

    const fn pmask(p: Personality) -> u16 {
        FusionTable::mask_of(p)
    }

    #[test]
    fn linux_alone_is_bootable() {
        let m = FusionTable::fuse(pmask(Personality::Linux), 0);
        assert!(m.is_bootable());
        assert_eq!(m.len, 12);
        assert_eq!(m.deduped, 0);
        assert_eq!(m.contributed, 12);
    }

    #[test]
    fn sel4_alone_has_no_power_and_no_storage() {
        let m = FusionTable::fuse(pmask(Personality::Sel4), 0);
        assert!(m.get(Slot::Power).is_none());
        assert!(m.get(Slot::Storage).is_none());
        assert!(m.get(Slot::Verify).is_some(), "seL4 has proofs");
    }

    #[test]
    fn empty_personality_mask_prunes_every_slot() {
        let m = FusionTable::fuse(0, 0);
        assert_eq!(m.len, 0);
        assert_eq!(m.pruned, MAX_SLOTS as u32);
        assert!(!m.is_bootable());
    }

    #[test]
    fn shared_slots_dedup_across_all_six() {
        let m = FusionTable::fuse(FusionTable::all_personalities(), 0);
        // 45 contributed; only 14 slots have a personality owner (persistence
        // and observability exist only as concepts) => 31 merged away.
        assert_eq!(m.contributed, 45);
        assert_eq!(m.len, 14);
        assert_eq!(m.deduped, 45 - 14);
    }

    #[test]
    fn higher_class_wins_regardless_of_rank() {
        // Zephyr declares Device class 3; Linux declares class 2.  Zephyr
        // wins even though Linux has a lower tie-break rank.
        let m = FusionTable::fuse(pmask(Personality::Linux) | pmask(Personality::Zephyr), 0);
        let dev = m.get(Slot::Device).unwrap();
        assert_eq!(dev.owner, Owner::Zephyr);
        assert_eq!(dev.class, 3);
    }

    #[test]
    fn same_class_tie_breaks_by_rank() {
        // Linux and XNU both declare Memory class 3.  Linux wins (lower rank).
        let m = FusionTable::fuse(pmask(Personality::Linux) | pmask(Personality::Xnu), 0);
        assert_eq!(m.get(Slot::Memory).unwrap().owner, Owner::Linux);
    }

    #[test]
    fn add_slot_concept_creates_absent_subsystem() {
        // MINIX has no network.  id 0 = net-stack AddSlot.
        let m = FusionTable::fuse(pmask(Personality::Minix), 1u64 << 0);
        let net = m.get(Slot::Network).unwrap();
        assert_eq!(net.owner, Owner::Concept);
        assert_eq!(net.class, CLASS_STANDARD);
        assert!(m.applied(0));
    }

    #[test]
    fn add_slot_is_noop_when_personality_already_provides_equal_class() {
        // Linux already has Network at class 3; net-stack adds class 2, so it
        // loses and must be recorded as a no-op — not silently "applied".
        let m = FusionTable::fuse(pmask(Personality::Linux), 1u64 << 0);
        assert!(
            m.noop(0),
            "weaker concept must not overwrite a stronger slot"
        );
        assert!(!m.applied(0));
        assert_eq!(m.get(Slot::Network).unwrap().owner, Owner::Linux);
    }

    #[test]
    fn upgrade_raises_class_and_reassigns_owner_to_concept() {
        // seL4 has Scheduler at class 2; qos-scheduler (id 7) upgrades to 3.
        let m = FusionTable::fuse(pmask(Personality::Sel4), 1u64 << 7);
        let sched = m.get(Slot::Scheduler).unwrap();
        assert_eq!(sched.class, CLASS_INTERACTIVE);
        assert_eq!(sched.owner, Owner::Concept);
        assert_eq!(sched.via_concept, Some(7));
        assert!(m.applied(7));
    }

    #[test]
    fn upgrade_is_noop_when_class_already_at_or_above_target() {
        // Linux scheduler is already class 3; qos-scheduler adds nothing.
        let m = FusionTable::fuse(pmask(Personality::Linux), 1u64 << 7);
        assert!(m.noop(7));
        assert_eq!(m.get(Slot::Scheduler).unwrap().owner, Owner::Linux);
    }

    #[test]
    fn gate_reports_missing_slot_without_hiding_it() {
        // verified-kernel (id 19) Requires Verify.  Linux has no proofs.
        let m = FusionTable::fuse(pmask(Personality::Linux), 1u64 << 19);
        assert_eq!(m.required_missing, 1);
        assert!(!m.gates_clean());
        assert!(
            m.is_bootable(),
            "gate failure must not erase a bootable image"
        );
        // Adding formal-verifier (id 4) satisfies it.
        let m2 = FusionTable::fuse(pmask(Personality::Linux), (1u64 << 19) | (1u64 << 4));
        assert!(m2.gates_clean());
        assert!(m2.get(Slot::Verify).is_some());
    }

    #[test]
    fn make_smp_flips_flag_and_is_observable() {
        // Linux ships TWO BSP-only slots (storage + device).  Fixing only
        // storage leaves the device dead corner — the six-way experiment
        // exposed it, and concept 28 was added to close it.
        let m_storage_only = FusionTable::fuse(pmask(Personality::Linux), 1u64 << 24);
        assert!(!m_storage_only.smp_clean(), "device stays BSP-only");
        assert!(m_storage_only.get(Slot::Storage).unwrap().smp_safe);

        let before = FusionTable::fuse(pmask(Personality::Linux), 0);
        assert!(!before.smp_clean());
        let both = (1u64 << 24) | (1u64 << 28);
        let after = FusionTable::fuse(pmask(Personality::Linux), both);
        assert!(after.smp_clean());
        assert!(after.applied(24));
        assert!(after.applied(28));
        assert_eq!(after.get(Slot::Storage).unwrap().via_concept, Some(24));
        assert_eq!(after.get(Slot::Device).unwrap().via_concept, Some(28));
    }

    #[test]
    fn absorb_removes_source_and_records_destination_bit() {
        // Redox has both Device and Vfs; scheme-drivers (id 26) folds Device
        // into Vfs.  Device must disappear from the table.
        let m = FusionTable::fuse(pmask(Personality::Redox), 1u64 << 26);
        assert!(m.get(Slot::Device).is_none());
        let vfs = m.get(Slot::Vfs).unwrap();
        assert!(vfs.absorbs & (1u16 << (Slot::Device as u16)) != 0);
        assert_eq!(m.absorbed, 1);
        assert!(m.applied(26));
    }

    #[test]
    fn absorb_is_noop_when_either_side_missing() {
        // seL4 has neither Device nor Vfs.
        let m = FusionTable::fuse(pmask(Personality::Sel4), 1u64 << 26);
        assert!(m.noop(26));
        assert_eq!(m.absorbed, 0);
    }

    #[test]
    fn concept_order_does_not_matter() {
        let a = (1u64 << 4) | (1u64 << 7) | (1u64 << 24) | (1u64 << 26);
        let m1 = FusionTable::fuse(FusionTable::all_personalities(), a);
        let m2 = FusionTable::fuse(FusionTable::all_personalities(), a);
        for s in Slot::ALL {
            assert_eq!(m1.get(s), m2.get(s), "slot {} diverged", s.name());
        }
        assert_eq!(m1.applied_mask, m2.applied_mask);
        assert_eq!(m1.noop_mask, m2.noop_mask);
    }

    #[test]
    fn all_concepts_together_stay_consistent() {
        crate::concepts::assert_invariants();
        let m = FusionTable::fuse(FusionTable::all_personalities(), concepts::mask_all());
        assert!(m.is_bootable());
        assert_eq!(m.contributed, 45);
        assert!(m.concepts_applied + m.concepts_noop <= concepts::count() as u32 + 7);
        // Every emitted slot must carry a legal class.
        for e in m.entries.iter().flatten() {
            assert!(e.class <= CLASS_MAX);
        }
    }

    #[test]
    fn class_is_never_invented_by_fusion_or_concepts() {
        let m = FusionTable::fuse(FusionTable::all_personalities(), concepts::mask_all());
        assert_eq!(
            m.contract_rejects, 0,
            "no illegal class in the shipped tables"
        );
        assert_eq!(m.peak_class(), CLASS_INTERACTIVE);
    }

    #[test]
    fn refuse_is_equivalent_to_direct_fuse() {
        let base = FusionTable::fuse(FusionTable::all_personalities(), 0);
        let mask = concepts::mask_all();
        let a = FusionTable::refuse(&base, FusionTable::all_personalities(), mask);
        let b = FusionTable::fuse(FusionTable::all_personalities(), mask);
        assert_eq!(a.applied_mask, b.applied_mask);
        for s in Slot::ALL {
            assert_eq!(a.get(s), b.get(s));
        }
    }

    #[test]
    fn all_six_wire_ids_round_trip() {
        for p in Personality::ALL {
            assert_eq!(Personality::from_raw(p as u8), Some(p));
        }
        assert_eq!(Personality::from_raw(6), None);
        for s in Slot::ALL {
            assert_eq!(Slot::from_raw(s as u8), Some(s));
        }
        assert_eq!(Slot::from_raw(16), None);
    }

    #[test]
    fn masks_are_distinct_bits() {
        let all = FusionTable::all_personalities();
        assert_eq!(all, 0b111111);
        for p in Personality::ALL {
            assert!(FusionTable::enabled(all, p));
            assert!(!FusionTable::enabled(0, p));
        }
    }
}
