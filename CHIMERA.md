# CHIMERA — design notes

*Local fusion laboratory. No remote. No claim of booting anything.*

## The honest boundary

A "kernel that can replace all kernels" is not something this experiment
claims. What it does claim is narrower and verifiable: given six kernel
designs reduced to their subsystem contributions, plus 29 named concepts, we
can compose one manifest and prove — from counters — which implementation
won each slot, which concepts actually changed something, and which
requirements went unsatisfied. That is a design-space instrument, not an OS.

## Why six personalities

| Kernel | Shape | What it contributes that others do not |
| :--- | :--- | :--- |
| Linux | monolithic | broadest slot coverage, real netstack + VFS + syscall ABI |
| seL4 | microkernel | capability space, synchronous endpoints, machine-checked proofs |
| Zephyr | RTOS | deterministic threads, tickless time, deep power states |
| Redox | microkernel | userspace schemes (drivers as processes), capability fds |
| XNU | hybrid | Mach IPC under a BSD syscall personality |
| MINIX | microkernel | message passing, servers in userspace |

The spread matters: fusing four microkernels (Amalgam) mostly rearranges
similar ideas. Fusing a monolith with three microkernels, an RTOS and a hybrid
forces real conflicts — same slot, different class — and those conflicts are
where the interesting behaviour is.

## The five effects, and why each is testable

1. **AddSlot** — a concept introduces a subsystem no personality provides.
   Test: MINIX + `net-stack` gains a network slot; Linux + `net-stack` is a
   no-op because Linux already owns network at a higher class.
2. **Upgrade** — raise a slot's class floor; the concept itself becomes owner
   at that class. The class is *taken from the concept's declaration*, never
   synthesized by the engine. Test: seL4 + `qos-scheduler` moves scheduler
   from ST to IN; Linux + the same concept is a no-op (already IN).
3. **Require** — a gate. Test: Linux + `verified-kernel` reports one missing
   requirement but stays bootable; adding `formal-verifier` clears it.
4. **MakeSmp** — flip a slot's SMP-safety flag, modelling a per-CPU lock.
   Test: Linux is not SMP-clean; storage lock alone is insufficient; storage
   + driver domains makes it clean.
5. **Absorb** — fold one subsystem into another, recording the absorbed slot
   as a bitmask on the winner. Test: Redox + `scheme-drivers` removes device
   and marks it absorbed into VFS.

## The rules that keep it honest

- **Class is never invented.** `0..3` only; out-of-range contributions and
  concepts are rejected and counted (`contract_rejects`), never clamped.
- **Every loser is counted.** A dedup is not silent — `deduped` increments for
  each displaced contribution.
- **No-ops are reported.** Enabling a concept that cannot act is recorded in
  `noop_mask`, not quietly treated as success.
- **Toggling order is irrelevant.** Two phases and ascending-id application
  make the output a pure function of the two bitmasks.
- **Gates are additive.** A failed gate never erases a bootable image; it is
  reported alongside bootability so you can see both facts at once.
- **Absorption is visible.** The winner carries an `absorbs` bitmask — you
  can always see which subsystem was folded into which.

## The finding: a device SMP dead corner

In E2 (six-way raw fusion), 14 slots are filled. Persistence and observability
have no personality owner — they exist only as concepts. More subtly, both
Linux and MINIX contribute a BSP-only device subsystem. Among the original
28 concepts, `percpu-locks` fixed storage but nothing fixed device. The
manifest honestly reported `smp_clean() == false`. Concept 28,
`smp-driver-domains`, was introduced to close exactly that gap. This is the
kind of result the instrument is for: a gap you would miss by eyeballing a
feature list.

## What is intentionally absent

- No real ELF, ring-3, paging, or interrupt code. This is host logic.
- No actor model, no eBPF runtime, no filesystem — only their *declarations*
  as slots and concepts.
- No claim that "fused" means "correct". A manifest is a design decision
  record; proving a fused kernel correct is a different (much larger) job.

## Reproduce

```sh
cargo test                 # 34 tests must pass
cargo run --release        # six experiments; final line must read PASS
```

The final invariant gate in `main.rs` checks: E1 bootable, E2 fills 14 slots,
E4 SMP-clean and gate-clean, and E5 gate-failing. If any of those change, the
binary exits nonzero.
