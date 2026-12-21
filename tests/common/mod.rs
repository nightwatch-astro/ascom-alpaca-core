//! Shared test devices.

use ascom_alpaca_core::device::Device;
use ascom_alpaca_core::safety_monitor::SafetyMonitor;
use ascom_alpaca_core::switch::Switch;
use ascom_alpaca_core::types::{AlpacaResult, DeviceType};

/// A safety monitor that overrides only `is_safe`; everything else keeps the trait defaults.
pub struct TestSafetyMonitor {
    pub name: &'static str,
    pub id: &'static str,
}

impl Device for TestSafetyMonitor {
    fn static_name(&self) -> &'static str {
        self.name
    }
    fn unique_id(&self) -> &'static str {
        self.id
    }
    fn device_type(&self) -> DeviceType {
        DeviceType::SafetyMonitor
    }
}

impl SafetyMonitor for TestSafetyMonitor {
    fn is_safe(&self) -> AlpacaResult<bool> {
        Ok(true)
    }
}

/// A switch that overrides only `max_switch`; everything else keeps the trait defaults.
pub struct TestSwitch;

impl Device for TestSwitch {
    fn static_name(&self) -> &'static str {
        "Test Switch"
    }
    fn unique_id(&self) -> &'static str {
        "test-sw-001"
    }
    fn device_type(&self) -> DeviceType {
        DeviceType::Switch
    }
}

impl Switch for TestSwitch {
    fn max_switch(&self) -> AlpacaResult<i32> {
        Ok(2)
    }
}
