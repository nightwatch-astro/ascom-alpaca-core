//! Wire shape of the response envelopes. Round-trips for arbitrary values are in `properties.rs`.

use ascom_alpaca_core::types::{AlpacaError, AlpacaResponse, MethodResponse};

#[test]
fn alpaca_response_ok_bool() {
    let resp = AlpacaResponse::ok(true).with_transaction(1, 42);
    insta::assert_json_snapshot!(resp, @r#"
    {
      "Value": true,
      "ErrorNumber": 0,
      "ErrorMessage": "",
      "ClientTransactionID": 1,
      "ServerTransactionID": 42
    }
    "#);
}

#[test]
fn alpaca_response_error_has_no_value() {
    let resp = AlpacaResponse::<bool>::from_error(AlpacaError::NotConnected("offline".into()));
    insta::assert_json_snapshot!(resp, @r#"
    {
      "ErrorNumber": 1031,
      "ErrorMessage": "offline",
      "ClientTransactionID": 0,
      "ServerTransactionID": 0
    }
    "#);
}

#[test]
fn alpaca_response_not_implemented() {
    let resp = AlpacaResponse::<bool>::not_implemented("pulse_guide");
    insta::assert_json_snapshot!(resp, @r#"
    {
      "ErrorNumber": 1024,
      "ErrorMessage": "pulse_guide is not implemented",
      "ClientTransactionID": 0,
      "ServerTransactionID": 0
    }
    "#);
}

#[test]
fn method_response_ok() {
    let resp = MethodResponse::ok().with_transaction(1, 42);
    insta::assert_json_snapshot!(resp, @r#"
    {
      "ErrorNumber": 0,
      "ErrorMessage": "",
      "ClientTransactionID": 1,
      "ServerTransactionID": 42
    }
    "#);
}

#[test]
fn method_response_error() {
    let resp = MethodResponse::from_error(AlpacaError::InvalidWhileParked("can't slew".into()));
    insta::assert_json_snapshot!(resp, @r#"
    {
      "ErrorNumber": 1032,
      "ErrorMessage": "can't slew",
      "ClientTransactionID": 0,
      "ServerTransactionID": 0
    }
    "#);
}

#[test]
fn forward_compat_extra_fields_ignored() {
    let json = r#"{
        "Value": true,
        "ErrorNumber": 0,
        "ErrorMessage": "",
        "ClientTransactionID": 0,
        "ServerTransactionID": 0,
        "FutureField": "ignored"
    }"#;
    let parsed: AlpacaResponse<bool> = serde_json::from_str(json).unwrap();
    assert_eq!(parsed.value, Some(true));
}

#[test]
fn normalize_params_lowercases_keys() {
    use ascom_alpaca_core::types::params::normalize_params;
    use std::collections::HashMap;

    let mut params = HashMap::new();
    params.insert("ClientID".to_string(), "42".to_string());
    params.insert("ClientTransactionID".to_string(), "1".to_string());
    params.insert("Connected".to_string(), "true".to_string());

    let normalized = normalize_params(params);
    assert!(normalized.contains_key("clientid"));
    assert!(normalized.contains_key("clienttransactionid"));
    assert!(normalized.contains_key("connected"));
    assert_eq!(normalized["clientid"], "42");
}
