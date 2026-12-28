//! Evidence classes: results in one class never substitute for another.

/// Where a result was observed. The org's honest-scope policy treats these as
/// distinct evidence: a host run does not prove guest behavior, a bounded
/// model check is not an implementation proof, and QEMU is not hardware.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum EvidenceClass {
    /// Native host process.
    Host,
    /// Bounded model / state-space check.
    BoundedModel,
    /// Guest run under pinned QEMU.
    QemuGuest,
    /// Qualified physical hardware.
    Hardware,
}

impl EvidenceClass {
    /// Rank used only for reporting order, never for substitution.
    pub fn rank(&self) -> u8 {
        match self {
            EvidenceClass::Host => 0,
            EvidenceClass::BoundedModel => 1,
            EvidenceClass::QemuGuest => 2,
            EvidenceClass::Hardware => 3,
        }
    }

    /// True when `self` may stand in as evidence for `other` in a gate that
    /// demands `other`. Only same-class substitution is allowed; a gate never
    /// accepts a weaker or merely different class.
    pub fn substitutes_for(self, demanded: EvidenceClass) -> bool {
        self == demanded
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_class_substitutes() {
        assert!(EvidenceClass::QemuGuest.substitutes_for(EvidenceClass::QemuGuest));
    }

    #[test]
    fn different_classes_do_not_substitute() {
        assert!(!EvidenceClass::Host.substitutes_for(EvidenceClass::QemuGuest));
        assert!(!EvidenceClass::BoundedModel.substitutes_for(EvidenceClass::Hardware));
        assert!(!EvidenceClass::Hardware.substitutes_for(EvidenceClass::Host));
    }
}