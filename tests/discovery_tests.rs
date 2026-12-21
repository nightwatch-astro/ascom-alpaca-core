use ascom_alpaca_core::discovery::{
    validate_probe, DiscoveryResponse, DEFAULT_DISCOVERY_PORT, DISCOVERY_PROBE, IPV6_MULTICAST,
};

/// Values fixed by the Alpaca discovery specification.
#[test]
fn spec_constants() {
    assert_eq!(DISCOVERY_PROBE, "alpacadiscovery1");
    assert_eq!(DEFAULT_DISCOVERY_PORT, 32227);
    assert_eq!(IPV6_MULTICAST, "ff12::a1:9aca");
}

#[test]
fn validate_probe_accepts_only_the_exact_probe() {
    assert!(validate_probe(b"alpacadiscovery1"));
    for payload in [
        &b"alpacadiscovery2"[..],
        b"",
        b"alpacadiscovery",
        b"ALPACADISCOVERY1",
        b"alpacadiscovery1\n",
        b" alpacadiscovery1",
    ] {
        assert!(!validate_probe(payload), "{payload:?} must be rejected");
    }
}

/// Wire field name, and (compile-time) that a client can deserialize the response.
#[test]
fn discovery_response_wire_shape() {
    fn assert_deserialize_owned<T: serde::de::DeserializeOwned>() {}
    assert_deserialize_owned::<DiscoveryResponse>();

    let resp = DiscoveryResponse { alpaca_port: 32888 };
    let json = serde_json::to_value(&resp).unwrap();
    assert_eq!(json["AlpacaPort"], 32888);
}
