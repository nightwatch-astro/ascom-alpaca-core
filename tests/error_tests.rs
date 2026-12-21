//! Error codes the ASCOM Alpaca specification fixes, and the `from_code` boundaries.
//! The mapping for every `u32` is covered by `properties.rs`.

use ascom_alpaca_core::types::{AlpacaError, RegistryError};

type Variant = fn(String) -> AlpacaError;

/// Each spec code maps to its variant and back, keeping the message.
#[test]
fn spec_error_codes() {
    let cases: [(u32, Variant); 9] = [
        (0x400, AlpacaError::NotImplemented),
        (0x401, AlpacaError::InvalidValue),
        (0x402, AlpacaError::ValueNotSet),
        (0x407, AlpacaError::NotConnected),
        (0x408, AlpacaError::InvalidWhileParked),
        (0x409, AlpacaError::InvalidWhileSlaved),
        (0x40B, AlpacaError::InvalidOperationException),
        (0x40C, AlpacaError::ActionNotImplemented),
        (0x40E, AlpacaError::OperationCancelled),
    ];

    for (code, variant) in cases {
        let expected = variant("msg".into());
        assert_eq!(
            expected.error_code(),
            i32::try_from(code).unwrap(),
            "error_code for 0x{code:X}"
        );
        let parsed = AlpacaError::from_code(code, "msg".into());
        assert_eq!(parsed, expected, "from_code for 0x{code:X}");
        assert_eq!(parsed.error_message(), "msg", "message for 0x{code:X}");
    }
}

/// Driver-specific codes are exactly `0x500..=0xFFF`; the codes next to that range,
/// and the unassigned standard codes, are `Unknown`.
#[test]
fn driver_error_range_boundaries() {
    for code in [0x500, 0x501, 0x7FF, 0xFFE, 0xFFF] {
        assert_eq!(
            AlpacaError::from_code(code, "driver".into()),
            AlpacaError::DriverError {
                code,
                message: "driver".into()
            },
            "0x{code:X} is a driver error"
        );
        assert_eq!(
            AlpacaError::DriverError {
                code,
                message: String::new()
            }
            .error_code(),
            i32::try_from(code).unwrap()
        );
    }

    for code in [
        0, 0x3FF, 0x403, 0x406, 0x40A, 0x40D, 0x40F, 0x4FF, 0x1000, 9999,
    ] {
        assert_eq!(
            AlpacaError::from_code(code, "ignored".into()),
            AlpacaError::Unknown(code),
            "0x{code:X} is unknown"
        );
    }
}

#[test]
fn unknown_error_has_fixed_message_and_keeps_code() {
    let err = AlpacaError::Unknown(9999);
    assert_eq!(err.error_code(), 9999);
    assert_eq!(err.error_message(), "Unknown error");
}

/// Public contract: both error types implement `std::error::Error` and can cross threads.
#[test]
fn error_types_are_std_errors() {
    fn assert_std_error<E: std::error::Error + Send + Sync + 'static>() {}
    assert_std_error::<AlpacaError>();
    assert_std_error::<RegistryError>();
}
