#![cfg(feature = "all-devices")]

mod common;

use ascom_alpaca_core::registry::{ClientTracker, DeviceRegistry, TransactionCounter};
use ascom_alpaca_core::safety_monitor::SafetyMonitor;
use ascom_alpaca_core::switch::Switch;
use ascom_alpaca_core::types::{DeviceType, RegistryError};
use common::{TestSafetyMonitor, TestSwitch};

fn safety_monitor(name: &'static str, id: &'static str) -> Box<dyn SafetyMonitor> {
    Box::new(TestSafetyMonitor { name, id })
}

/// Device numbers count per type, in registration order: the second safety monitor is
/// number 1 even with a switch registered between the two.
#[test]
fn device_numbers_per_type() {
    let mut registry = DeviceRegistry::new();
    let sw: Box<dyn Switch> = Box::new(TestSwitch);
    registry.register(safety_monitor("SM1", "sm-001"));
    registry.register(sw);
    registry.register(safety_monitor("SM2", "sm-002"));

    assert_eq!(
        registry
            .get_device(DeviceType::SafetyMonitor, 0)
            .unwrap()
            .unique_id(),
        "sm-001"
    );
    assert_eq!(
        registry
            .get_device(DeviceType::SafetyMonitor, 1)
            .unwrap()
            .unique_id(),
        "sm-002"
    );
    assert_eq!(
        registry
            .get_device(DeviceType::Switch, 0)
            .unwrap()
            .unique_id(),
        "test-sw-001"
    );

    assert!(registry.get_safety_monitor(1).unwrap().is_safe().unwrap());
    assert_eq!(registry.get_switch(0).unwrap().max_switch().unwrap(), 2);
}

#[test]
fn lookup_of_missing_device_reports_type_and_number() {
    let mut registry = DeviceRegistry::new();
    assert!(matches!(
        registry.get_safety_monitor(0),
        Err(RegistryError::DeviceNotFound {
            device_type: DeviceType::SafetyMonitor,
            device_number: 0
        })
    ));

    registry.register(safety_monitor("SM1", "sm-001"));
    assert!(registry.get_safety_monitor(0).is_ok());
    // Number 1 does not exist, and a switch is not found under the safety-monitor type.
    assert!(matches!(
        registry.get_safety_monitor(1),
        Err(RegistryError::DeviceNotFound {
            device_number: 1,
            ..
        })
    ));
    assert!(registry.get_device(DeviceType::Switch, 0).is_err());
}

/// `/management/v1/configureddevices`: numbers restart at 0 for each type.
#[test]
fn configured_devices() {
    let mut registry = DeviceRegistry::new();
    let sw: Box<dyn Switch> = Box::new(TestSwitch);
    registry.register(safety_monitor("Weather Safe", "ws-001"));
    registry.register(sw);
    registry.register(safety_monitor("Roof Safe", "rs-002"));

    let configured = registry.configured_devices();
    let summary: Vec<_> = configured
        .iter()
        .map(|d| {
            (
                d.device_name.as_str(),
                d.device_type,
                d.device_number,
                d.unique_id.as_str(),
            )
        })
        .collect();
    assert_eq!(
        summary,
        [
            ("Weather Safe", DeviceType::SafetyMonitor, 0, "ws-001"),
            ("Test Switch", DeviceType::Switch, 0, "test-sw-001"),
            ("Roof Safe", DeviceType::SafetyMonitor, 1, "rs-002"),
        ]
    );
}

#[test]
fn transaction_counter_monotonic() {
    let counter = TransactionCounter::new();

    let first = counter.next();
    let second = counter.next();
    let third = counter.next();

    assert_eq!(first, 1);
    assert_eq!(second, 2);
    assert_eq!(third, 3);
}

#[test]
fn transaction_counter_thread_safe() {
    use std::sync::Arc;

    let counter = Arc::new(TransactionCounter::new());
    let mut handles = vec![];

    for _ in 0..10 {
        let c = Arc::clone(&counter);
        handles.push(std::thread::spawn(move || {
            (0..100).map(|_| c.next()).collect::<Vec<_>>()
        }));
    }

    let mut all_ids: Vec<u32> = handles
        .into_iter()
        .flat_map(|h| h.join().unwrap())
        .collect();
    all_ids.sort_unstable();
    all_ids.dedup();

    assert_eq!(all_ids.len(), 1000, "All IDs should be unique");
}

/// A client times out only when strictly older than `now - timeout`; one seen exactly at the
/// threshold stays. The threshold saturates at 0 instead of underflowing.
#[test]
fn client_tracker_timeout_boundaries() {
    let mut tracker = ClientTracker::new();
    tracker.record_activity(1, 149);
    tracker.record_activity(4, 100);
    tracker.record_activity(2, 150);
    tracker.record_activity(3, 200);
    assert!([1, 2, 3, 4].into_iter().all(|id| tracker.is_connected(id)));

    // Two stale clients expire in one call, whatever order the tracker visits them in.
    let mut expired = tracker.check_timeouts(250, 100);
    expired.sort_unstable();
    assert_eq!(expired, vec![1, 4]);
    assert!(!tracker.is_connected(1));
    assert!(!tracker.is_connected(4));
    assert!(tracker.is_connected(2));
    assert!(tracker.is_connected(3));

    assert!(
        tracker.check_timeouts(50, 100).is_empty(),
        "timeout longer than now must not underflow"
    );
    assert!(tracker.is_connected(2));
}

#[test]
fn client_tracker_disconnect() {
    let mut tracker = ClientTracker::new();
    tracker.record_activity(42, 100);
    assert!(tracker.is_connected(42));

    tracker.disconnect(42);
    assert!(!tracker.is_connected(42));
}
