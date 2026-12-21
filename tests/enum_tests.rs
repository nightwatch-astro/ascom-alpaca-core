//! Wire values the ASCOM Alpaca specification fixes: the integer each enum variant
//! serializes to, and the lowercase URL path of each device type.
#![cfg(feature = "all-devices")]

use ascom_alpaca_core::camera::{CameraState, SensorType};
use ascom_alpaca_core::cover_calibrator::{CalibratorState, CoverState};
use ascom_alpaca_core::dome::ShutterState;
use ascom_alpaca_core::telescope::{
    AlignmentMode, AxisRates, DriveRate, EquatorialSystem, SideOfPier,
};
use ascom_alpaca_core::types::{DeviceType, GuideDirection};

/// One test per enum: each variant serializes to the spec number and parses back from it.
macro_rules! spec_values {
    ($test:ident, $ty:ty, [$(($variant:expr, $number:expr)),+ $(,)?]) => {
        #[test]
        fn $test() {
            $(
                let variant: $ty = $variant;
                let json = serde_json::to_value(variant).unwrap();
                assert_eq!(json, $number, "{} serializes to the spec number", stringify!($variant));
                let parsed: $ty = serde_json::from_value(json).unwrap();
                assert_eq!(parsed, variant, "{} parses from the spec number", stringify!($variant));
            )+
        }
    };
}

spec_values!(
    camera_state_values,
    CameraState,
    [
        (CameraState::Idle, 0),
        (CameraState::Waiting, 1),
        (CameraState::Exposing, 2),
        (CameraState::Reading, 3),
        (CameraState::Download, 4),
        (CameraState::Error, 5),
    ]
);

spec_values!(
    sensor_type_values,
    SensorType,
    [
        (SensorType::Monochrome, 0),
        (SensorType::Color, 1),
        (SensorType::RGGB, 2),
        (SensorType::CMYG, 3),
        (SensorType::CMYG2, 4),
        (SensorType::LRGB, 5),
    ]
);

spec_values!(
    guide_direction_values,
    GuideDirection,
    [
        (GuideDirection::North, 0),
        (GuideDirection::South, 1),
        (GuideDirection::East, 2),
        (GuideDirection::West, 3),
    ]
);

spec_values!(
    calibrator_state_values,
    CalibratorState,
    [
        (CalibratorState::NotPresent, 0),
        (CalibratorState::Off, 1),
        (CalibratorState::NotReady, 2),
        (CalibratorState::Ready, 3),
        (CalibratorState::Unknown, 4),
        (CalibratorState::Error, 5),
    ]
);

spec_values!(
    cover_state_values,
    CoverState,
    [
        (CoverState::NotPresent, 0),
        (CoverState::Closed, 1),
        (CoverState::Moving, 2),
        (CoverState::Open, 3),
        (CoverState::Unknown, 4),
        (CoverState::Error, 5),
    ]
);

spec_values!(
    shutter_state_values,
    ShutterState,
    [
        (ShutterState::Open, 0),
        (ShutterState::Closed, 1),
        (ShutterState::Opening, 2),
        (ShutterState::Closing, 3),
        (ShutterState::Error, 4),
    ]
);

spec_values!(
    alignment_mode_values,
    AlignmentMode,
    [
        (AlignmentMode::AltAz, 0),
        (AlignmentMode::Polar, 1),
        (AlignmentMode::GermanPolar, 2),
    ]
);

// `Unknown` is -1 in the spec, the only negative discriminant.
spec_values!(
    side_of_pier_values,
    SideOfPier,
    [
        (SideOfPier::East, 0),
        (SideOfPier::West, 1),
        (SideOfPier::Unknown, -1),
    ]
);

spec_values!(
    drive_rate_values,
    DriveRate,
    [
        (DriveRate::Sidereal, 0),
        (DriveRate::Lunar, 1),
        (DriveRate::Solar, 2),
        (DriveRate::King, 3),
    ]
);

spec_values!(
    equatorial_system_values,
    EquatorialSystem,
    [
        (EquatorialSystem::Other, 0),
        (EquatorialSystem::Topocentric, 1),
        (EquatorialSystem::J2000, 2),
        (EquatorialSystem::J2050, 3),
        (EquatorialSystem::B1950, 4),
    ]
);

/// The lowercase path segment of each device type, as used in `/api/v1/{type}/{n}/...`.
/// Serde uses the same string, and rejects anything else.
#[test]
fn device_type_path_values() {
    let cases = [
        (DeviceType::Camera, "camera"),
        (DeviceType::CoverCalibrator, "covercalibrator"),
        (DeviceType::Dome, "dome"),
        (DeviceType::FilterWheel, "filterwheel"),
        (DeviceType::Focuser, "focuser"),
        (DeviceType::ObservingConditions, "observingconditions"),
        (DeviceType::Rotator, "rotator"),
        (DeviceType::SafetyMonitor, "safetymonitor"),
        (DeviceType::Switch, "switch"),
        (DeviceType::Telescope, "telescope"),
    ];

    for (device_type, path) in cases {
        assert_eq!(device_type.as_path(), path, "as_path for {device_type:?}");
        assert_eq!(
            DeviceType::from_path(path),
            Some(device_type),
            "from_path for {path}"
        );
        let json = serde_json::to_value(device_type).unwrap();
        assert_eq!(json, path, "serialized form of {device_type:?}");
        let parsed: DeviceType = serde_json::from_value(json).unwrap();
        assert_eq!(parsed, device_type, "deserialized form of {path}");
    }
}

/// Paths are case-sensitive and exact: the spec's URLs are lowercase.
#[test]
fn device_type_rejects_non_spec_paths() {
    for path in [
        "",
        "Camera",
        "CAMERA",
        "camera ",
        "filter_wheel",
        "focus",
        "telescope/0",
    ] {
        assert_eq!(DeviceType::from_path(path), None, "from_path({path:?})");
        assert!(
            serde_json::from_value::<DeviceType>(serde_json::json!(path)).is_err(),
            "deserializing {path:?} must fail"
        );
    }
}

/// Wire field names, and (compile-time) that a client can deserialize the rates.
#[test]
fn axis_rates_wire_field_names() {
    fn assert_deserialize_owned<T: serde::de::DeserializeOwned>() {}
    assert_deserialize_owned::<AxisRates>();

    let json = serde_json::to_value(AxisRates {
        minimum: 0.0,
        maximum: 4.178,
    })
    .unwrap();
    assert_eq!(json, serde_json::json!({"Minimum": 0.0, "Maximum": 4.178}));
}
