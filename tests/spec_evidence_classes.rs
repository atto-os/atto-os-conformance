//! Integration: conformance evidence classes against the spec's
//! machine-readable contract (atto-os-spec, `contract`).
//!
//! The spec encodes the four evidence classes as strings; conformance
//! encodes them as `EvidenceClass`. The two must stay in 1:1
//! correspondence, and neither may substitute for another.

use attos_conformance::EvidenceClass;
use attos_spec::contract::{EVIDENCE_CLASSES, FOUNDATION_VERSION};

fn from_spec(name: &str) -> Option<EvidenceClass> {
    match name {
        "host-only" => Some(EvidenceClass::Host),
        "bounded-model" => Some(EvidenceClass::BoundedModel),
        "qemu-guest" => Some(EvidenceClass::QemuGuest),
        "physical-hardware" => Some(EvidenceClass::Hardware),
        _ => None,
    }
}

#[test]
fn spec_evidence_classes_map_one_to_one() {
    assert_eq!(EVIDENCE_CLASSES.len(), 4);
    let mut seen = Vec::new();
    for name in EVIDENCE_CLASSES {
        let class = from_spec(name).expect("every spec evidence class has a conformance counterpart");
        assert!(!seen.contains(&class), "duplicate mapping for {name}");
        seen.push(class);
    }
    assert_eq!(seen.len(), 4);
}

#[test]
fn no_class_substitutes_for_another() {
    let classes = [
        EvidenceClass::Host,
        EvidenceClass::BoundedModel,
        EvidenceClass::QemuGuest,
        EvidenceClass::Hardware,
    ];
    for a in classes {
        for b in classes {
            assert_eq!(a.substitutes_for(b), a == b, "{a:?} vs {b:?}");
        }
    }
}

#[test]
fn foundation_version_is_pinned() {
    assert_eq!(FOUNDATION_VERSION, "foundation-v1");
}
