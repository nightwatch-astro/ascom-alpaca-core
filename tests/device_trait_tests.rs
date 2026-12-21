//! The `Device` trait defaults: every method a driver does not override answers
//! `NotImplemented` (0x400), as the ASCOM specification requires.
#![cfg(feature = "all-devices")]

mod common;

use ascom_alpaca_core::device::Device;
use ascom_alpaca_core::safety_monitor::SafetyMonitor;
use ascom_alpaca_core::switch::Switch;
use ascom_alpaca_core::types::AlpacaError;
use common::{TestSafetyMonitor, TestSwitch};

macro_rules! assert_not_implemented {
    ($($call:expr),+ $(,)?) => {
        $(
            assert!(
                matches!($call, Err(AlpacaError::NotImplemented(_))),
                "{} must default to NotImplemented",
                stringify!($call)
            );
        )+
    };
}

#[test]
fn device_defaults_return_not_implemented() {
    let sm = TestSafetyMonitor {
        name: "SM",
        id: "sm-1",
    };
    assert_not_implemented!(
        sm.connected(),
        sm.set_connected(true),
        sm.connecting(),
        sm.connect(),
        sm.disconnect(),
        sm.description(),
        sm.driver_info(),
        sm.driver_version(),
        sm.interface_version(),
        sm.name(),
        sm.supported_actions(),
        sm.action("test", ""),
        sm.command_blind("test", false),
        sm.command_bool("test", false),
        sm.command_string("test", false),
        sm.device_state(),
    );
}

#[test]
fn switch_defaults_return_not_implemented() {
    let sw = TestSwitch;
    assert_not_implemented!(
        sw.can_write(0),
        sw.set_switch(0, true),
        sw.get_switch(0),
        sw.get_switch_value(0),
        sw.get_switch_name(0),
        sw.get_switch_description(0),
    );
}

/// Public contract: device traits are `Send + Sync`, so registries can be shared across threads.
#[test]
fn device_traits_are_send_sync() {
    fn assert_send_sync<T: Send + Sync + ?Sized>() {}
    assert_send_sync::<dyn Device>();
    assert_send_sync::<dyn SafetyMonitor>();
    assert_send_sync::<dyn Switch>();
}
