//! Compile against the two local checkouts using check-logical-events.sh.
use atto_os_volucro::Timeline;
use vm_domain::DomainRegistry;
use vm_scheduler::{atto_time::*, Scheduler, SchedulerError};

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
