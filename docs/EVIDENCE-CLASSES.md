# Evidence classes and receipts

New doc added by the foundation PR; existing docs (`admission.md`) untouched.

## Contract

- **Closed outcome set**: every receipt is exactly `Pass`, `Fail`,
  `Unsupported`, or `NotExecuted`. No "maybe", no silent skip.
- **Pass requires evidence**: a `Pass` receipt must record a nonzero count of
  executed tests/assertions. Zero-step jobs construct as `NotExecuted`, never
  `Pass`.
- **Evidence classes are distinct**: `Host`, `BoundedModel`, `QemuGuest`, and
  `Hardware` results never substitute for one another. A host PASS does not
  admit a gate that demands guest or hardware evidence, and a bounded model
  check is not an implementation proof.
- **Aggregate admission**: a `Report` admits only when every collected gate
  holds at least one valid `Pass` receipt in the demanded class. An empty
  report is blocked, not admitted.

## What is tested

- `Pass` with zero executed tests is rejected at construction.
- `Fail` / `Unsupported` / `NotExecuted` never admit, even with executed tests.
- Class substitution is identity-only.
- Report admission, first-blocking-gate reporting, and the empty-report case.

## What is not yet proven

- No CI gate consumes these receipts yet; the crate is the data model only.
- No cross-repo aggregation (a fleet-wide report) exists yet.
- Receipts here are self-consistent data, not yet emitted by real runs.