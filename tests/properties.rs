//! Property tests: error-code mapping, response envelopes, parameter names, discovery probe.
// `code as i32` is the documented wrap of `AlpacaError::error_code`.
#![allow(clippy::cast_possible_wrap, clippy::cast_sign_loss)]

use ascom_alpaca_core::discovery::{validate_probe, DISCOVERY_PROBE};
use ascom_alpaca_core::types::params::normalize_params;
use ascom_alpaca_core::types::{AlpacaError, AlpacaResponse, MethodResponse};
use proptest::prelude::*;
use proptest::test_runner::RngSeed;
use std::collections::HashMap;

/// PR runs replay the same inputs every time. `PROPTEST_RNG_SEED` still overrides the seed.
fn pinned_config() -> ProptestConfig {
    let mut config = ProptestConfig::default();
    if matches!(config.rng_seed, RngSeed::Random) {
        config.rng_seed = RngSeed::Fixed(0x1A6E_B17E);
    }
    config
}

const STANDARD_CODES: [u32; 9] = [
    0x400, 0x401, 0x402, 0x407, 0x408, 0x409, 0x40B, 0x40C, 0x40E,
];

/// Codes biased towards the interesting ranges, so every branch of `from_code` is reached.
fn any_code() -> impl Strategy<Value = u32> {
    prop_oneof![
        prop::sample::select(STANDARD_CODES.to_vec()),
        0x3F0u32..0x1010,
        any::<u32>(),
    ]
}

proptest! {
    #![proptest_config(pinned_config())]

    /// `from_code` classifies every code as the spec says, and `error_code` reports the same
    /// number back (codes above `i32::MAX` wrap, as documented).
    #[test]
    fn from_code_classifies_and_preserves_code(code in any_code(), message in ".{0,20}") {
        let err = AlpacaError::from_code(code, message.clone());
        prop_assert_eq!(err.error_code(), code as i32);
        match code {
            0x500..=0xFFF => prop_assert_eq!(&err, &AlpacaError::DriverError { code, message }),
            c if STANDARD_CODES.contains(&c) => {
                let generic = matches!(err, AlpacaError::DriverError { .. } | AlpacaError::Unknown(_));
                prop_assert!(!generic);
                prop_assert_eq!(err.error_message(), message.as_str());
            }
            _ => prop_assert_eq!(&err, &AlpacaError::Unknown(code)),
        }
    }

    /// Rebuilding an error from its own code and message gives the same error.
    #[test]
    fn error_round_trips_through_code(code in any_code(), message in ".{0,20}") {
        let err = AlpacaError::from_code(code, message);
        let rebuilt = AlpacaError::from_code(err.error_code() as u32, err.error_message().to_string());
        prop_assert_eq!(rebuilt, err);
    }

    /// A success envelope carries the value, code 0 and both transaction ids through JSON,
    /// under the spec field names and nothing else.
    #[test]
    fn ok_response_round_trips(value in prop::collection::vec(any::<i32>(), 0..8), client in any::<u32>(), server in any::<u32>()) {
        let resp = AlpacaResponse::ok(value.clone()).with_transaction(client, server);
        let json = serde_json::to_value(&resp).unwrap();

        let mut keys: Vec<&str> = json.as_object().unwrap().keys().map(String::as_str).collect();
        keys.sort_unstable();
        prop_assert_eq!(keys, ["ClientTransactionID", "ErrorMessage", "ErrorNumber", "ServerTransactionID", "Value"]);

        let parsed: AlpacaResponse<Vec<i32>> = serde_json::from_value(json).unwrap();
        prop_assert_eq!(parsed.value, Some(value));
        prop_assert_eq!(parsed.error_number, 0);
        prop_assert_eq!(parsed.error_message, "");
        prop_assert_eq!((parsed.client_transaction_id, parsed.server_transaction_id), (client, server));
    }

    /// An error envelope has no `Value` key and carries the error code and message.
    #[test]
    fn error_response_round_trips(code in any_code(), message in ".{0,20}", client in any::<u32>(), server in any::<u32>()) {
        let err = AlpacaError::from_code(code, message);
        let expected_message = err.error_message().to_string();

        let resp = AlpacaResponse::<String>::from_error(err.clone()).with_transaction(client, server);
        let json = serde_json::to_value(&resp).unwrap();
        prop_assert!(json.get("Value").is_none());
        let parsed: AlpacaResponse<String> = serde_json::from_value(json).unwrap();
        prop_assert_eq!(parsed.value, None);
        prop_assert_eq!(parsed.error_number, err.error_code());
        prop_assert_eq!(&parsed.error_message, &expected_message);
        prop_assert_eq!((parsed.client_transaction_id, parsed.server_transaction_id), (client, server));

        let method = MethodResponse::from_error(err.clone()).with_transaction(client, server);
        let parsed: MethodResponse = serde_json::from_value(serde_json::to_value(&method).unwrap()).unwrap();
        prop_assert_eq!(parsed.error_number, err.error_code());
        prop_assert_eq!(&parsed.error_message, &expected_message);
        prop_assert_eq!((parsed.client_transaction_id, parsed.server_transaction_id), (client, server));
    }

    /// Whatever the case of the names sent, normalizing gives the lowercase names with their
    /// values; normalizing again changes nothing.
    #[test]
    fn normalize_params_lowercases_keys(params in prop::collection::hash_map("[a-z]{1,8}", ("[a-z0-9]{0,4}", any::<bool>()), 0..6)) {
        let sent: HashMap<String, String> = params
            .iter()
            .map(|(key, (value, upper))| (if *upper { key.to_uppercase() } else { key.clone() }, value.clone()))
            .collect();
        let expected: HashMap<String, String> = params.into_iter().map(|(key, (value, _))| (key, value)).collect();

        let normalized = normalize_params(sent);
        prop_assert_eq!(&normalized, &expected);
        prop_assert_eq!(normalize_params(normalized), expected);
    }

    /// Changing any single byte of the probe makes it invalid; the probe itself stays valid.
    #[test]
    fn probe_with_one_byte_changed_is_rejected(index in 0..DISCOVERY_PROBE.len(), byte in any::<u8>()) {
        let mut payload = DISCOVERY_PROBE.as_bytes().to_vec();
        prop_assert!(validate_probe(&payload));
        prop_assume!(payload[index] != byte);
        payload[index] = byte;
        prop_assert!(!validate_probe(&payload));
    }
}
