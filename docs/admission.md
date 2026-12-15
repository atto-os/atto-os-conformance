# Evidence admission

Record source commit and tree, compiler commit, toolchain, target, guest image hash, configuration, test ID, executed step count, outcome and artifact hashes. Outcomes: PASS, FAIL, UNSUPPORTED, NOT_EXECUTED. PASS requires nonzero executed assertions on the named artifact. Empty CI jobs are NOT_EXECUTED. Host-only, bounded model, QEMU guest and physical hardware results are different evidence classes.

## First gates

- BOOT-01: Atto-generated freestanding code prints a guest marker under QEMU without a host guest kernel. A Rust-only boot does not pass this gate.
- DST-01: repeated run from equal pinned initial configuration produces equal canonical event order.
- DST-02: changed trace or mismatched configuration fails replay.
- RT-01: qualified physical hardware timing and schedulability evidence (not QEMU).
- PARITY-01: run identical portable scalar fixtures on each claimed backend, including negative hosted-only API admission for freestanding targets.
- MODEL-01: bounded state exploration records state bounds, transitions, properties and counterexamples; never promote to implementation proof.

LLVM is the initial freestanding target. Mini and Cranelift are candidates, not certified. Java/.NET/JS/Wasm hosted compatibility is a separate target class. No gate is claimed executed by this document.
