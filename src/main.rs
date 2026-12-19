// SPDX-License-Identifier: BSD-3-Clause
//! Chimera experiment runner — prints reproducible fusion manifests.

use chimera::concepts::{self, CONCEPTS};
use chimera::fusion::{Experiment, FusionTable};
use chimera::model::{Personality, Slot};

fn pmask(ps: &[Personality]) -> u16 {
    let mut m = 0u16;
    for p in ps.iter() {
        m |= FusionTable::mask_of(*p);
    }
    m
}

fn cbit(id: u16) -> u64 {
    1u64 << id
}

fn class_name(c: u8) -> &'static str {
    match c {
        0 => "BG",
        1 => "UT",
        2 => "ST",
        3 => "IN",
        _ => "??",
    }
}

fn print_manifest(exp: &Experiment) {
    let m = exp.run();
    println!("\n=== {} ===", exp.name);
    println!(
        "personalities={:06b} concepts_enabled={} contributed={} winners={} deduped={} pruned={}",
        exp.personalities,
        exp.concepts.count_ones(),
        m.contributed,
        m.len,
        m.deduped,
        m.pruned
    );
    println!(
        "concepts: applied={} noop={} absorbed={} contract_rejects={}",
        m.concepts_applied, m.concepts_noop, m.absorbed, m.contract_rejects
    );
    println!(
        "gates: required_missing={} clean={} | bootable={} smp_clean={} peak_class={}",
        m.required_missing,
        m.gates_clean(),
        m.is_bootable(),
        m.smp_clean(),
        class_name(m.peak_class())
    );
    println!("--- fused slots ---");
    println!(
        "  {:<14} {:<6} {:<8} {:<6} {:<5} absorbs",
        "slot", "class", "owner", "via", "smp"
    );
    for s in Slot::ALL {
        if let Some(e) = m.get(s) {
            let via = match e.via_concept {
                Some(id) => concepts::name(id).to_string(),
                None => "-".to_string(),
            };
            let mut absorbed = Vec::new();
            for other in Slot::ALL {
                if e.absorbs & (1u16 << other as u16) != 0 {
                    absorbed.push(other.name());
                }
            }
            println!(
                "  {:<14} {:<6} {:<8} {:<6} {:<5} {}",
                s.name(),
                class_name(e.class),
                e.owner.name(),
                via,
                if e.smp_safe { "yes" } else { "NO" },
                if absorbed.is_empty() {
                    "-".to_string()
                } else {
                    absorbed.join(",")
                }
            );
        }
    }

    let applied: Vec<&str> = CONCEPTS
        .iter()
        .filter(|c| m.applied(c.id))
        .map(|c| c.name)
        .collect();
    println!("applied concepts: {}", applied.join(", "));
}

fn main() {
    let all6 = FusionTable::all_personalities();
    let linux = pmask(&[Personality::Linux]);
    let sel4 = pmask(&[Personality::Sel4]);

    // E1 — a single monolith, no concepts: the control group.
    let e1 = Experiment::new("E1 linux-only baseline", linux, 0);
    print_manifest(&e1);

    // E2 — fuse all six personalities, still no concepts.  This is where the
    // device-SMP dead corner and the two concept-only slots show up.
    let e2 = Experiment::new("E2 six-way raw fusion", all6, 0);
    print_manifest(&e2);

    // E3 — AddSlot concepts only: fill persistence + observability so the
    // image covers all sixteen subsystem slots.
    let e3 = Experiment::new(
        "E3 six-way + AddSlot concepts",
        all6,
        concepts::mask_add_slots(),
    );
    print_manifest(&e3);

    // E4 — full stack: all 29 concepts enabled over all six personalities.
    let e4 = Experiment::new(
        "E4 everything (six-way + all concepts)",
        all6,
        concepts::mask_all(),
    );
    print_manifest(&e4);

    // E5 — a deliberately broken setup: verified-kernel gate (id 19) on Linux
    // with no verifier concept.  Fusion must still boot but fail the gate.
    let e5 = Experiment::new("E5 broken gate (no verifier)", linux, cbit(19));
    print_manifest(&e5);

    // E6 — seL4 alone gets a QoS scheduler and capability security: concepts
    // that upgrade slots seL4 already owns.
    let e6 = Experiment::new(
        "E6 sel4 + scheduler/security upgrades",
        sel4,
        cbit(7) | cbit(8),
    );
    print_manifest(&e6);

    println!("\n--- invariant check ---");
    match (
        e1.run().is_bootable(),
        e2.run().len,
        e4.run().smp_clean(),
        e4.run().gates_clean(),
        e5.run().gates_clean(),
    ) {
        (true, 14, true, true, false) => println!("PASS: all experiment assertions held"),
        other => {
            println!("FAIL: unexpected tuple {:?}", other);
            std::process::exit(1);
        }
    }
}
