//! `ImageData` type codes and the `ImageBytes` binary layout. Round-trips for arbitrary
//! shapes are in `image_properties.rs`.
#![cfg(feature = "camera")]

use ascom_alpaca_core::camera::image::{imagebytes, ImageArrayResponse, ImageData};

/// ASCOM element type codes (1 = i16, 2 = i32, 3 = f64) and ranks (2 = mono, 3 = colour).
#[test]
fn image_type_and_rank_codes() {
    let cases = [
        (ImageData::I16_2D(vec![]), 1, 2),
        (ImageData::I32_2D(vec![]), 2, 2),
        (ImageData::F64_2D(vec![]), 3, 2),
        (ImageData::I16_3D(vec![]), 1, 3),
        (ImageData::I32_3D(vec![]), 2, 3),
        (ImageData::F64_3D(vec![]), 3, 3),
    ];
    for (data, image_type, rank) in cases {
        assert_eq!(data.image_type(), image_type, "image_type of {data:?}");
        assert_eq!(data.rank(), rank, "rank of {data:?}");
    }
}

#[test]
fn dimensions_are_plane_row_column() {
    assert_eq!(
        ImageData::I16_2D(vec![vec![0; 4]; 3]).dimensions(),
        (3, 4, 0)
    );
    assert_eq!(
        ImageData::F64_3D(vec![vec![vec![0.0; 5]; 4]; 3]).dimensions(),
        (3, 4, 5)
    );
    assert_eq!(ImageData::I32_2D(vec![]).dimensions(), (0, 0, 0));
}

/// The JSON image response uses the spec field names `Type`, `Rank` and `Value`, and each
/// element type puts its pixels in `Value` as nested arrays.
#[test]
fn json_image_response_wire_shape() {
    let cases = [
        (
            ImageData::I16_2D(vec![vec![1, -2, 3], vec![4, 5, 6]]),
            serde_json::json!({"Type": 1, "Rank": 2, "Value": [[1, -2, 3], [4, 5, 6]]}),
        ),
        (
            ImageData::I32_2D(vec![vec![1, 2, 3], vec![4, 5, 6]]),
            serde_json::json!({"Type": 2, "Rank": 2, "Value": [[1, 2, 3], [4, 5, 6]]}),
        ),
    ];
    for (data, expected) in cases {
        let json = serde_json::to_value(data.to_response()).unwrap();
        assert_eq!(json, expected, "wire shape of {data:?}");

        let parsed: ImageArrayResponse = serde_json::from_value(json).unwrap();
        assert_eq!(parsed.image_type, data.image_type());
        assert_eq!(parsed.rank, data.rank());
        assert_eq!(parsed.value, expected["Value"]);
    }
}

/// Known-answer layout of a 2 x 3 `i16` image: the 44-byte little-endian header
/// followed by the pixels in row-major order.
#[test]
fn imagebytes_header_layout() {
    let data = ImageData::I16_2D(vec![vec![1, 2, 3], vec![4, 5, -6]]);
    let encoded = imagebytes::encode(&data, 7, 99, 42);

    let header: [i32; 11] = [
        1,  // metadata version
        7,  // error number
        99, // client transaction id
        42, // server transaction id
        44, // data start
        1,  // image element type (i16)
        1,  // transmission element type
        2,  // rank
        2,  // dimension 1
        3,  // dimension 2
        0,  // dimension 3
    ];
    let mut expected: Vec<u8> = header.iter().flat_map(|v| v.to_le_bytes()).collect();
    expected.extend([1i16, 2, 3, 4, 5, -6].iter().flat_map(|v| v.to_le_bytes()));
    assert_eq!(encoded, expected);
}

#[test]
fn imagebytes_decode_rejects_malformed_input() {
    let valid = imagebytes::encode(&ImageData::I32_2D(vec![vec![1, 2], vec![3, 4]]), 0, 0, 0);
    assert!(imagebytes::decode(&valid).is_ok());

    // Header one byte short.
    assert!(imagebytes::decode(&valid[..43]).is_err());
    // Pixel data one byte short.
    assert!(imagebytes::decode(&valid[..valid.len() - 1]).is_err());

    // data_start beyond the buffer.
    let mut bad_start = valid.clone();
    bad_start[16..20].copy_from_slice(&1000i32.to_le_bytes());
    assert!(imagebytes::decode(&bad_start).is_err());

    // Element types 0 and 4, and ranks 1 and 4, are not defined.
    for (offset, value) in [(20, 0i32), (20, 4), (28, 1), (28, 4)] {
        let mut bytes = valid.clone();
        bytes[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
        assert!(
            imagebytes::decode(&bytes).is_err(),
            "field at {offset} = {value}"
        );
    }
}
