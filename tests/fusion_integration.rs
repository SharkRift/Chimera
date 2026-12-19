// SPDX-License-Identifier: BSD-3-Clause
//! End-to-end checks against the public API, independent of internal tests.

use chimera::concepts::{self, CONCEPTS};
use chimera::fusion::{Experiment, FusionTable};
use chimera::model::{Owner, Personality, Slot, CLASS_INTERACTIVE, CLASS_MAX};

#[test]
fn concept_pool_is_large_and_well_formed() {
    assert_eq!(CONCEPTS.len(), 29);
    concepts::assert_invariants();
    assert_eq!(concepts::mask_all().count_ones(), 29);
}

#[test]
fn six_personalities_cover_fourteen_slots() {
    let m = FusionTable::fuse(FusionTable::all_personalities(), 0);
    assert_eq!(m.len, 14);
    assert!(m.get(Slot::Persistence).is_none());
    assert!(m.get(Slot::Observability).is_none());
    assert!(m.gates_clean());
}

#[test]
fn concepts_fill_the_two_personality_free_slots() {
    let m = FusionTable::fuse(FusionTable::all_personalities(), concepts::mask_add_slots());
    assert!(m.get(Slot::Persistence).is_some());
    assert!(m.get(Slot::Observability).is_some());
    assert_eq!(m.len, 16);
}

#[test]
fn full_stack_is_bootable_smp_clean_and_gate_clean() {
    let m = FusionTable::fuse(FusionTable::all_personalities(), concepts::mask_all());
    assert!(m.is_bootable());
    assert!(m.smp_clean());
    assert!(m.gates_clean());
    assert_eq!(m.contract_rejects, 0);
    assert_eq!(m.peak_class(), CLASS_INTERACTIVE);
}

#[test]
fn concepts_only_win_where_no_personality_reaches_the_same_class() {
    let m = FusionTable::fuse(FusionTable::all_personalities(), concepts::mask_all());
    // Scheduler stays with Linux (both class IN, personality wins tie).
    assert_eq!(m.get(Slot::Scheduler).unwrap().owner, Owner::Linux);
    // Persistence/observability have no personality owner, so concepts own.
    assert_eq!(m.get(Slot::Persistence).unwrap().owner, Owner::Concept);
    assert_eq!(m.get(Slot::Observability).unwrap().owner, Owner::Concept);
    // Storage is upgraded to IN by virtio-storage; concept owns it.
    assert_eq!(m.class_of(Slot::Storage), Some(CLASS_MAX));
}

#[test]
fn gate_failure_is_reported_but_does_not_erase_bootability() {
    let linux = FusionTable::mask_of(Personality::Linux);
    let broken = FusionTable::fuse(linux, 1u64 << 19);
    assert_eq!(broken.required_missing, 1);
    assert!(!broken.gates_clean());
    assert!(broken.is_bootable());
    let fixed = FusionTable::fuse(linux, (1u64 << 19) | (1u64 << 4));
    assert!(fixed.gates_clean());
}

#[test]
fn experiment_api_matches_direct_fusion() {
    let e = Experiment::new(
        "check",
        FusionTable::all_personalities(),
        concepts::mask_all(),
    );
    let via_api = e.run();
    let direct = FusionTable::fuse(e.personalities, e.concepts);
    assert_eq!(via_api.applied_mask, direct.applied_mask);
    assert_eq!(via_api.len, direct.len);
    for s in Slot::ALL {
        assert_eq!(via_api.get(s), direct.get(s));
    }
}
