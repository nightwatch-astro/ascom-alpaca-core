//! Fuzz harnesses. `cargo test` replays a bounded run; `cargo bolero test fuzz_imagebytes_decode` fuzzes.
#![cfg(feature = "camera")]
// Header fields are i32 on the wire; every value cast here is a u8 or a small sum.
#![allow(clippy::cast_possible_wrap, clippy::cast_possible_truncation)]

use ascom_alpaca_core::camera::image::imagebytes;
use ascom_alpaca_core::types::DeviceType;

/// A header with every field free, but dimensions kept small (a decoder allocates
/// `dim1 * dim2 * dim3` pixels before it reads them, so unbounded dimensions are an
/// allocation test, not a parser test). Pixel bytes are cycled from `body` to the length
/// the header asks for, so well-formed images are reached; `cut` then truncates some inputs.
#[derive(Debug, bolero::TypeGenerator)]
struct Frame {
    version: i32,
    error_number: i32,
    client_tx: u32,
    server_tx: u32,
    data_start: u8,
    image_type: u8,
    transmission_type: i32,
    rank: u8,
    dim1: u8,
    dim2: u8,
    dim3: u8,
    body: Vec<u8>,
    cut: u8,
}

/// Invariant: `decode` never panics. When it accepts a frame, it describes the dimensions the
/// header gave, and re-encoding it reproduces the pixel bytes that were read.
#[test]
fn fuzz_imagebytes_decode() {
    bolero::check!()
        .with_type::<Frame>()
        .with_iterations(256)
        .for_each(|f| {
            let (dim1, dim2, dim3) = (
                usize::from(f.dim1 % 6),
                usize::from(f.dim2 % 6),
                usize::from(f.dim3 % 6),
            );
            let data_start = 44 + usize::from(f.data_start % 4);
            let element = match f.image_type % 5 {
                1 => 2,
                3 => 8,
                _ => 4,
            };
            let pixels = if f.rank % 4 == 3 {
                dim1 * dim2 * dim3
            } else {
                dim1 * dim2
            } * element;

            let mut bytes = Vec::new();
            for field in [
                f.version,
                f.error_number,
                f.client_tx as i32,
                f.server_tx as i32,
                data_start as i32,
                i32::from(f.image_type % 5),
                f.transmission_type,
                i32::from(f.rank % 4),
                dim1 as i32,
                dim2 as i32,
                dim3 as i32,
            ] {
                bytes.extend(field.to_le_bytes());
            }
            bytes.resize(data_start, 0);
            bytes.extend(f.body.iter().copied().cycle().take(if f.body.is_empty() {
                0
            } else {
                pixels
            }));
            bytes.truncate(bytes.len().saturating_sub(usize::from(f.cut % 3)));

            if let Ok(image) = imagebytes::decode(&bytes) {
                assert_eq!(i32::from(f.image_type % 5), image.image_type());
                assert_eq!(i32::from(f.rank % 4), image.rank());
                let reencoded = imagebytes::encode(&image, 0, 0, 0);
                assert_eq!(reencoded[44..], bytes[data_start..data_start + pixels]);
            }
        });
}

/// Invariant: `from_path` accepts a string only when it is exactly the path of the device
/// type it returns.
#[test]
fn fuzz_device_type_from_path() {
    bolero::check!()
        .with_type::<String>()
        .with_iterations(256)
        .for_each(|s| {
            if let Some(device_type) = DeviceType::from_path(s) {
                assert_eq!(device_type.as_path(), s);
            }
        });
}
