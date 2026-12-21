//! Aggregate reports: a gate admits only when every receipt it collects is a
//! valid PASS in the demanded evidence class.

use std::collections::BTreeMap;

use crate::evidence::EvidenceClass;
use crate::receipt::Receipt;

/// Aggregated verdict for a whole conformance run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    Admitted,
    /// First blocking gate in lexicographic order, with the reason.
    Blocked(String, String),
}

/// A report groups receipts by gate and applies the admission rule.
#[derive(Debug, Clone, Default)]
pub struct Report {
    entries: BTreeMap<String, Vec<Receipt>>,
}

impl Report {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, receipt: Receipt) {
        self.entries.entry(receipt.gate.clone()).or_default().push(receipt);
    }

    pub fn gates(&self) -> impl Iterator<Item = &str> {
        self.entries.keys().map(String::as_str)
    }

    /// Admission rule: for every gate, at least one receipt must be a valid
    /// PASS **in the demanded evidence class**. A PASS observed only on the
    /// host does not admit a QEMU-guest gate, and a gate with no receipts at
    /// all is blocked (an empty job is not a pass).
    pub fn verdict(&self, demanded: EvidenceClass) -> Verdict {
        if self.entries.is_empty() {
            return Verdict::Blocked(String::new(), "empty report".to_string());
        }
        for (gate, receipts) in &self.entries {
            let ok = receipts.iter().any(|r| {
                r.admits() && r.class.substitutes_for(demanded)
            });
            if !ok {
                let reason = if receipts.is_empty() {
                    "no receipts".to_string()
                } else {
                    format!(
                        "{} receipt(s) but no valid {} PASS",
                        receipts.len(),
                        demanded_label(demanded)
                    )
                };
                return Verdict::Blocked(gate.clone(), reason);
            }
        }
        Verdict::Admitted
    }
}

fn demanded_label(class: EvidenceClass) -> &'static str {
    match class {
        EvidenceClass::Host => "host",
        EvidenceClass::BoundedModel => "bounded-model",
        EvidenceClass::QemuGuest => "qemu-guest",
        EvidenceClass::Hardware => "hardware",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn receipt(gate: &str, outcome: crate::receipt::Outcome, executed: u64, class: EvidenceClass) -> Receipt {
        Receipt::new("artifact", gate, outcome, executed, class).unwrap()
    }

    #[test]
    fn empty_report_is_blocked_not_admitted() {
        let report = Report::new();
        assert!(matches!(report.verdict(EvidenceClass::Host), Verdict::Blocked(..)));
    }

    #[test]
    fn all_gates_pass_admits() {
        let mut report = Report::new();
        report.add(receipt("a-gate", crate::receipt::Outcome::Pass, 3, EvidenceClass::Host));
        report.add(receipt("b-gate", crate::receipt::Outcome::Pass, 1, EvidenceClass::Host));
        assert_eq!(report.verdict(EvidenceClass::Host), Verdict::Admitted);
    }

    #[test]
    fn one_failing_gate_blocks() {
        let mut report = Report::new();
        report.add(receipt("a-gate", crate::receipt::Outcome::Pass, 3, EvidenceClass::Host));
        report.add(receipt("b-gate", crate::receipt::Outcome::Fail, 3, EvidenceClass::Host));
        match report.verdict(EvidenceClass::Host) {
            Verdict::Blocked(gate, _) => assert_eq!(gate, "b-gate"),
            other => panic!("expected blocked, got {other:?}"),
        }
    }

    #[test]
    fn host_pass_does_not_admit_a_guest_demand() {
        let mut report = Report::new();
        report.add(receipt("guest-gate", crate::receipt::Outcome::Pass, 5, EvidenceClass::Host));
        assert!(matches!(
            report.verdict(EvidenceClass::QemuGuest),
            Verdict::Blocked(..)
        ));
    }
}