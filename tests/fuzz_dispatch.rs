// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Bolero harnesses for the `ConformU` dispatcher's request parsing:
//! `parse_device_path` and `parse_query`.
//!
//! Under `cargo test`/`cargo nextest` each `fuzz_*` test replays a fixed list of
//! cases and generates `FUZZ_CASES` more (default 0, so PR runs generate none; the
//! heavy tier sets 32). `cargo bolero test <target>` explores without that bound.
//! The harness bodies are plain functions, so a fixed list of cases exercises the
//! same assertions.
//!
//! Invariants:
//! - neither parser panics on arbitrary text;
//! - a path built as `/api/v1/<type>/<number>/<method>` parses back to that type,
//!   number and the lowercased method, whatever follows the method;
//! - a path with another API prefix, an unknown device type or a non-numeric
//!   device number parses to `None`;
//! - a query built from percent-encoded pairs parses back to those pairs.
#![cfg(feature = "conformu")]

use std::collections::HashMap;
use std::fmt::Write as _;

use ascom_alpaca_core::conformu::dispatch::{parse_device_path, parse_query};
use ascom_alpaca_core::types::DeviceType;

/// Generated cases per `fuzz_*` test: the `FUZZ_CASES` variable, 0 when unset or invalid.
/// `cargo bolero test` ignores it.
fn cases() -> usize {
    std::env::var("FUZZ_CASES")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(0)
}

/// Independent table of the ten Alpaca device paths; not derived from `as_path`.
const PATHS: [(&str, DeviceType); 10] = [
    ("camera", DeviceType::Camera),
    ("covercalibrator", DeviceType::CoverCalibrator),
    ("dome", DeviceType::Dome),
    ("filterwheel", DeviceType::FilterWheel),
    ("focuser", DeviceType::Focuser),
    ("observingconditions", DeviceType::ObservingConditions),
    ("rotator", DeviceType::Rotator),
    ("safetymonitor", DeviceType::SafetyMonitor),
    ("switch", DeviceType::Switch),
    ("telescope", DeviceType::Telescope),
];

/// `text` with every `/` replaced, so it is one path segment.
fn one_segment(text: &str) -> String {
    text.replace('/', "_")
}

/// A well-formed device path with an arbitrary method and trailing segments parses back
/// to its parts; breaking one part makes it `None`.
fn check_constructed_path(
    pick: u8,
    number: u32,
    method: &str,
    tail: &[String],
    leading_slashes: u8,
) {
    let (type_name, device_type) = PATHS[usize::from(pick) % PATHS.len()];
    let method = one_segment(method);
    let lead = "/".repeat(usize::from(leading_slashes % 3));
    let mut path = format!("{lead}api/v1/{type_name}/{number}/{method}");
    for segment in tail {
        path.push('/');
        path.push_str(segment);
    }
    assert_eq!(
        parse_device_path(&path),
        Some((device_type, number, method.to_lowercase())),
        "{path:?}"
    );

    let wrong_version = format!("{lead}api/v2/{type_name}/{number}/{method}");
    assert_eq!(parse_device_path(&wrong_version), None, "{wrong_version:?}");
    let unknown_type = format!("{lead}api/v1/{type_name}x/{number}/{method}");
    assert_eq!(parse_device_path(&unknown_type), None, "{unknown_type:?}");
    let bad_number = format!("{lead}api/v1/{type_name}/n{number}/{method}");
    assert_eq!(parse_device_path(&bad_number), None, "{bad_number:?}");
    let too_short = format!("{lead}api/v1/{type_name}/{number}");
    assert_eq!(parse_device_path(&too_short), None, "{too_short:?}");
}

/// Arbitrary text never panics; when it parses, it is a path of the documented shape.
fn check_arbitrary_path(text: &str) {
    if let Some((device_type, number, method)) = parse_device_path(text) {
        let parts: Vec<&str> = text.trim_start_matches('/').split('/').collect();
        assert!(parts.len() >= 5, "{text:?}");
        assert_eq!((parts[0], parts[1]), ("api", "v1"), "{text:?}");
        assert_eq!(
            DeviceType::from_path(parts[2]),
            Some(device_type),
            "{text:?}"
        );
        assert_eq!(parts[3].parse::<u32>().ok(), Some(number), "{text:?}");
        assert_eq!(method, parts[4].to_lowercase(), "{text:?}");
    }
}

/// Percent-encode the ASCII bytes of `value`: letters and digits stay, a space becomes `+`
/// or `%20` by `plus`, every other byte becomes `%XX`. Returns the encoded text and the
/// ASCII text it stands for.
fn encode_value(value: &str, plus: bool) -> (String, String) {
    let mut encoded = String::new();
    let mut plain = String::new();
    for c in value.chars().filter(char::is_ascii) {
        plain.push(c);
        match c {
            c if c.is_ascii_alphanumeric() => encoded.push(c),
            ' ' if plus => encoded.push('+'),
            c => write!(encoded, "%{:02X}", c as u8).expect("writing to a String"),
        }
    }
    (encoded, plain)
}

/// A query of `key=value` pairs with encoded values parses to the same pairs; a repeated
/// key keeps its last value. Arbitrary text never panics and every key is free of `&`.
fn check_query(pairs: &[(u8, String, bool)], arbitrary: &str) {
    let mut parts = Vec::new();
    let mut expected = HashMap::new();
    for (key_pick, value, plus) in pairs {
        let key = format!("k{}", key_pick % 6);
        let (encoded, plain) = encode_value(value, *plus);
        parts.push(format!("{key}={encoded}"));
        expected.insert(key, plain);
    }
    // Empty segments between pairs are ignored.
    let query = parts.join("&&");
    assert_eq!(parse_query(&query), expected, "{query:?}");

    for (key, _) in parse_query(arbitrary) {
        assert!(!key.contains('&'), "{arbitrary:?}");
    }
}

#[test]
fn fuzz_parse_device_path() {
    check_constructed_path(0, 0, "Connected", &[], 0);
    check_constructed_path(9, u32::MAX, "ImageArray", &["extra".to_owned()], 2);
    check_arbitrary_path("/api/v1/camera/0/Connected");
    check_arbitrary_path("/api/v1/camera/-1/connected");
    check_arbitrary_path("");
    bolero::check!()
        .with_type::<(u8, u32, String, Vec<String>, u8, String)>()
        .with_iterations(cases())
        .for_each(|(pick, number, method, tail, lead, text)| {
            check_constructed_path(*pick, *number, method, tail, *lead);
            check_arbitrary_path(text);
        });
}

#[test]
fn fuzz_parse_query() {
    // A bare key keeps an empty value, and only the first `=` splits a pair.
    let bare_and_nested = parse_query("flag&a=x=y");
    assert_eq!(bare_and_nested.get("flag").map(String::as_str), Some(""));
    assert_eq!(bare_and_nested.get("a").map(String::as_str), Some("x=y"));
    assert_eq!(bare_and_nested.len(), 2);
    check_query(&[], "");
    check_query(&[(0, "a b&c=d%".to_owned(), true)], "a=1&b=%zz&=x&&c");
    check_query(
        &[(1, "x".to_owned(), false), (1, "y".to_owned(), false)],
        "%%%",
    );
    bolero::check!()
        .with_type::<(Vec<(u8, String, bool)>, String)>()
        .with_iterations(cases())
        .for_each(|(pairs, text)| check_query(pairs, text));
}
