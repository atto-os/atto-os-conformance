//! Integration: conformance receipt outcomes against the spec's
//! closed receipt classes (atto-os-spec, `receipt`).
//!
//! `Outcome` and `ReceiptClass` are the same four-class closed set
//! encoded two ways. The mapping must be 1:1, spellings must
//! round-trip through `ReceiptClass::parse`, and a zero-executed
//! PASS must be rejected in favour of NOT_EXECUTED.

use attos_conformance::{EvidenceClass, Outcome, Receipt, ReceiptError};
use attos_spec::receipt::ReceiptClass;

fn to_spec(outcome: Outcome) -> ReceiptClass {
    match outcome {
        Outcome::Pass => ReceiptClass::Pass,
        Outcome::Fail => ReceiptClass::Fail,
        Outcome::Unsupported => ReceiptClass::Unsupported,
        Outcome::NotExecuted => ReceiptClass::NotExecuted,
    }
}

#[test]
fn outcomes_map_one_to_one_onto_spec_classes() {
    let outcomes = [
        Outcome::Pass,
        Outcome::Fail,
        Outcome::Unsupported,
        Outcome::NotExecuted,
    ];
    assert_eq!(ReceiptClass::ALL.len(), 4);
    let mut seen = Vec::new();
    for outcome in outcomes {
        let class = to_spec(outcome);
        assert!(!seen.contains(&class), "duplicate mapping for {outcome:?}");
        seen.push(class);
    }
    assert_eq!(seen.len(), 4);
}

#[test]
fn spec_spellings_round_trip() {
    for class in ReceiptClass::ALL {
        assert_eq!(ReceiptClass::parse(class.as_str()), Some(class));
        assert_eq!(class.to_string(), class.as_str());
    }
    assert_eq!(
        ReceiptClass::ALL.iter().map(|c| c.as_str()).collect::<Vec<_>>(),
        vec!["PASS", "FAIL", "UNSUPPORTED", "NOT_EXECUTED"]
    );
    for bad in ["pass", "OK", "SKIPPED", ""] {
        assert_eq!(ReceiptClass::parse(bad), None);
    }
}

#[test]
fn zero_executed_pass_is_rejected_in_favour_of_not_executed() {
    assert_eq!(
        Receipt::new("artifact", "gate", Outcome::Pass, 0, EvidenceClass::Host),
        Err(ReceiptError::PassRequiresNonzeroExecuted)
    );
    let not_executed = Receipt::new(
        "artifact",
        "gate",
        Outcome::NotExecuted,
        0,
        EvidenceClass::Host,
    )
    .unwrap();
    assert!(!not_executed.admits());
    assert_eq!(to_spec(not_executed.outcome), ReceiptClass::NotExecuted);

    let pass = Receipt::new("artifact", "gate", Outcome::Pass, 3, EvidenceClass::Host).unwrap();
    assert!(pass.admits());
    assert_eq!(to_spec(pass.outcome), ReceiptClass::Pass);
}
