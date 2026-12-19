# Chimera

A local, offline kernel-personality fusion laboratory. Six real kernel
personalities get fused into one self-consistent image; 29 independently
toggleable concepts each apply a deterministic, observable effect to the
result. No GitHub remote, no network, no dependencies — this is a pure host
logic experiment.

```
  Linux   seL4   Zephyr   Redox   XNU   MINIX      (personalities)
      \      |       |       /     |      /
       \     |       |      /      |     /
        +----+-------+-----+-------+----+
                    |
               fusion engine  <---- 29 concepts
                    |
              one fused manifest
```

## Why

The earlier `Amalgam` experiment fused four microkernel *declarations* into a
host-side image. Chimera asks a different question: if you take six real
kernels — including a monolith (Linux) and a hybrid (XNU) — and let a large
pool of named concepts act on the fused table, can you still prove exactly
what survived? The answer is enforceable because every rule is a counter and
every concept is a transform, not a label.

## The model

- **Slot** — one kernel subsystem (16 of them: scheduler, ipc, memory, ...,
  observability). The unit of dedup.
- **Contribution** — a personality's claim on a slot: class `0..3`, an `impl_id`
  tag, and an SMP-safety flag. Class values mirror Malus `contract::Class`.
- **Concept** — a named idea with exactly one `Effect`:
  - `AddSlot` — introduce a subsystem no personality provides
  - `Upgrade` — raise a slot's class floor (concept becomes owner)
  - `Require` — a gate that must hold, else `required_missing` increments
  - `MakeSmp` — make an existing slot SMP-safe (models a per-CPU lock)
  - `Absorb` — fold one subsystem into another
- **Manifest** — the result, with counters for everything: contributed,
  deduped, pruned, contract rejects, concepts applied/noop, absorbed, and
  gate violations.

Two-phase application (`AddSlot` first, then effects by ascending id) means
the result never depends on the order you toggled concepts.

## Run it

```sh
cargo test                 # 27 unit + 7 integration tests
cargo run --release        # prints six experiments + invariant check
```

`cargo run` executes:

| Experiment | What it shows |
| :--- | :--- |
| E1 | Linux alone — the control group |
| E2 | Six-way raw fusion — exposes two concept-only slots and the device-SMP dead corner |
| E3 | Six-way + `AddSlot` concepts — fills all 16 slots |
| E4 | Everything — 29 concepts over six personalities, fully SMP-clean and gate-clean |
| E5 | Broken gate — `verified-kernel` with no verifier: boots, but gate fails |
| E6 | seL4 + scheduler/security upgrades — one concept wins, one is a no-op |

## A finding worth keeping

The six-way experiment exposed a real gap: both Linux and MINIX ship a
BSP-only device tree, and none of the original concepts could make it
SMP-safe. Concept 28 (`smp-driver-domains`) was added specifically to close
that dead corner. The engine reported it — a no-op count never lied about a
concept "fixing" something it could not reach.

## Layout

```
src/model.rs          vocabulary: Slot, Class, Concept, Effect, Manifest
src/personalities.rs  compiled-in contribution tables for six kernels
src/concepts.rs       the 29-concept pool + invariant checks
src/fusion.rs         two-phase engine + gates + unit tests
src/main.rs           experiment runner
tests/                public-API integration tests
```

## Status

Local experiment only. No QEMU image, no ring-3 glue, no bootable binary —
this laboratory proves fusion *logic*, not a running kernel. See `CHIMERA.md`
for the design reasoning and the rules that keep the result honest.
