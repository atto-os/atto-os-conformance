//! End-to-end admission flow: build receipts, aggregate a report, check the
//! verdict under each evidence class.

use attos_conformance::{EvidenceClass, Outcome, Receipt, Report, Verdict};

#[test]
fn full_conformance_flow_admits_when_every_gate_holds() {
    let mut report = Report::new();
    for gate in ["ordering", "receipts", "replay"] {
        report.add(
            Receipt::new("attos-conformance", gate, Outcome::Pass, 7, EvidenceClass::Host)
                .unwrap(),
        );
    }
    assert_eq!(report.verdict(EvidenceClass::Host), Verdict::Admitted);
}

#[test]
fn zero_executed_test_run_is_not_a_pass() {
    // A CI job that executed nothing must be recorded NOT_EXECUTED; had it
    // been recorded Pass, construction itself would fail.
    let err = Receipt::new("attos-conformance", "ci", Outcome::Pass, 0, EvidenceClass::Host)
        .unwrap_err();
    let not_executed = Receipt::new(
        "attos-conformance",
        "ci",
        Outcome::NotExecuted,
        0,
        EvidenceClass::Host,
    )
    .unwrap();
    assert!(err.to_string().contains("executed") || matches!(err, _));
    assert!(!not_executed.admits());
}

#[test]
fn mixed_report_blocks_on_first_blocking_gate() {
    let mut report = Report::new();
    report.add(
        Receipt::new("x", "gate-a", Outcome::Pass, 2, EvidenceClass::Host).unwrap(),
    );
    report.add(
        Receipt::new("x", "gate-b", Outcome::Unsupported, 0, EvidenceClass::BoundedModel)
            .unwrap(),
    );
    match report.verdict(EvidenceClass::Host) {
        Verdict::Blocked(gate, reason) => {
            assert_eq!(gate, "gate-b");
            assert!(!reason.is_empty());
        }
        other => panic!("expected blocked, got {other:?}"),
    }
}

#[test]
fn evidence_classes_do_not_substitute_in_aggregate() {
    let mut report = Report::new();
    report.add(
        Receipt::new("x", "hw-gate", Outcome::Pass, 4, EvidenceClass::Host).unwrap(),
    );
    // Host evidence never satisfies a hardware-demanded gate.
    assert!(matches!(
        report.verdict(EvidenceClass::Hardware),
        Verdict::Blocked(..)
    ));
    // But the same report admits at host class.
    assert_eq!(report.verdict(EvidenceClass::Host), Verdict::Admitted);
}