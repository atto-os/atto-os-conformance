//! Logical event delivery v1 integration test (spec: atto-os-spec/logical-events-v1.md).
//!
//! This test drives the real `attos-volucro::Timeline` (pinned git
//! dependency, see Cargo.toml) through the reference trace from the
//! spec's Acceptance section.
//!
//! The `DomainRegistry`, `Scheduler` and `DeliveryCursor` below are
//! reference doubles implementing spec sections 4-5, written for this
//! test. They are NOT the external `tenant-vm.rs` crates
//! (`vm-domain`/`vm-scheduler`) that the original `check-logical-events.sh`
//! expected as local checkouts; those crates do not exist in this org,
//! and the original file also used `DeliveryCursor`/`DeliveryError`
//! without defining them, so it never compiled. The doubles pin the
//! observable behaviour the spec requires (ordinal/key/sequence checks,
//! consume-on-valid-delivery, per-tenant quota, fair poll order); a
//! real VM implementation must reproduce the same trace.
//!
//! Semantics implemented here:
//! - `DeliveryCursor::deliver` rejects a wrong ordinal, a non-increasing
//!   (tick, sequence) key, or the reserved sequence `u64::MAX` with
//!   `DeliveryError::OutOfOrder`, consuming nothing. A valid delivery
//!   consumes its ordinal, then calls the spawn closure; a spawn denial
//!   is reported as `DeliveryError::Rejected` and delivery continues.
//! - `Scheduler::spawn(owner, quota)` denies with
//!   `SchedulerError::TaskQuotaExceeded` when `owner` already has
//!   `quota` active tasks. `poll_next` serves tenants round-robin
//!   (fairness), not FIFO across tenants.

use attos_volucro::Timeline;

// ---------------------------------------------------------------------------
// Reference doubles (spec sections 4-5)
// ---------------------------------------------------------------------------

/// Opaque domain handle issued by the trusted host. Never a guest ID.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DomainId(u64);

pub struct DomainRegistry {
    next: u64,
}

impl DomainRegistry {
    pub fn new() -> Self {
        Self { next: 0 }
    }

    pub fn create(&mut self) -> DomainId {
        let id = DomainId(self.next);
        self.next += 1;
        id
    }
}

impl Default for DomainRegistry {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SchedulerError {
    TaskQuotaExceeded,
    UnknownTask,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Task {
    pub owner: DomainId,
    pub id: u64,
}

pub struct Scheduler {
    next_id: u64,
    /// Pending tasks per owner, in spawn order.
    pending: Vec<(DomainId, Vec<Task>)>,
    /// Spawn order of owners, for round-robin fairness.
    order: Vec<DomainId>,
    cursor: usize,
}

impl Scheduler {
    pub fn new() -> Self {
        Self {
            next_id: 0,
            pending: Vec::new(),
            order: Vec::new(),
            cursor: 0,
        }
    }

    pub fn spawn(&mut self, owner: DomainId, quota: usize) -> Result<Task, SchedulerError> {
        if self.active_count(owner) >= quota {
            return Err(SchedulerError::TaskQuotaExceeded);
        }
        let task = Task { owner, id: self.next_id };
        self.next_id += 1;
        if !self.pending.iter().any(|(o, _)| *o == owner) {
            self.pending.push((owner, Vec::new()));
            self.order.push(owner);
        }
        self.pending
            .iter_mut()
            .find(|(o, _)| *o == owner)
            .unwrap()
            .1
            .push(task);
        Ok(task)
    }

    /// Next task in round-robin tenant order (fairness), or `None`
    /// when no tenant has pending tasks.
    pub fn poll_next(&mut self) -> Option<Task> {
        if self.order.is_empty() {
            return None;
        }
        for _ in 0..self.order.len() {
            let owner = self.order[self.cursor % self.order.len()];
            self.cursor += 1;
            if let Some((_, queue)) = self.pending.iter_mut().find(|(o, _)| *o == owner) {
                if let Some(task) = queue.first().copied() {
                    return Some(task);
                }
            }
        }
        None
    }

    pub fn complete(&mut self, task: Task) -> Result<(), SchedulerError> {
        if let Some((_, queue)) = self.pending.iter_mut().find(|(o, _)| *o == task.owner) {
            if let Some(pos) = queue.iter().position(|t| t.id == task.id) {
                queue.remove(pos);
                return Ok(());
            }
        }
        Err(SchedulerError::UnknownTask)
    }

    pub fn active_count(&self, owner: DomainId) -> usize {
        self.pending
            .iter()
            .find(|(o, _)| *o == owner)
            .map(|(_, q)| q.len())
            .unwrap_or(0)
    }
}

impl Default for Scheduler {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeliveryError {
    OutOfOrder,
    Rejected(SchedulerError),
}

#[derive(Debug, Default)]
pub struct DeliveryCursor {
    next_ordinal: u64,
    last_key: Option<(u64, u64)>,
}

impl DeliveryCursor {
    pub fn deliver<T>(
        &mut self,
        ordinal: u64,
        tick: u64,
        sequence: u64,
        spawn: impl FnOnce() -> Result<T, SchedulerError>,
    ) -> Result<T, DeliveryError> {
        if ordinal != self.next_ordinal
            || sequence == u64::MAX
            || self.last_key.is_some_and(|last| (tick, sequence) <= last)
        {
            return Err(DeliveryError::OutOfOrder);
        }
        // Valid delivery: consume the ordinal even if spawning is denied.
        self.next_ordinal += 1;
        self.last_key = Some((tick, sequence));
        spawn().map_err(DeliveryError::Rejected)
    }
}

// ---------------------------------------------------------------------------
// Reference trace (spec Acceptance section)
// ---------------------------------------------------------------------------

#[test]
fn logical_delivery_preserves_tenant_fairness_and_quotas() {
    let mut registry = DomainRegistry::new();
    let a = registry.create();
    let b = registry.create();
    let mut queue = Timeline::<_, 4>::default();
    let mut scheduler = Scheduler::new();
    let mut cursor = DeliveryCursor::default();
    for (tick, tenant) in [(9, a), (4, a), (4, a), (4, b)] {
        queue.admit(tick, tenant).unwrap();
    }
    let mut trace = Vec::new();
    while let Some((ordinal, event)) = queue.dispatch() {
        let result = cursor.deliver(ordinal, event.tick, event.sequence, || {
            scheduler.spawn(event.target, 2)
        });
        trace.push((ordinal, event.tick, event.sequence, result.map(|task| task.owner)));
        assert_eq!(
            cursor.deliver(ordinal, event.tick, event.sequence, || scheduler.spawn(b, 2)),
            Err(DeliveryError::OutOfOrder)
        );
    }
    assert_eq!(trace, [
        (0, 4, 1, Ok(a)),
        (1, 4, 2, Ok(a)),
        (2, 4, 3, Ok(b)),
        (3, 9, 0, Err(DeliveryError::Rejected(SchedulerError::TaskQuotaExceeded))),
    ]);
    for expected in [a, b, a] {
        let task = scheduler.poll_next().unwrap();
        assert_eq!(task.owner, expected);
        scheduler.complete(task).unwrap();
    }
    assert_eq!(scheduler.poll_next(), None);
    assert_eq!((scheduler.active_count(a), scheduler.active_count(b)), (0, 0));
}
