//! Property tests for the `ImageBytes` binary encoding: every element type, rank 2 and 3,
//! arbitrary (including zero) dimensions.
#![cfg(feature = "camera")]

use ascom_alpaca_core::camera::image::{imagebytes, ImageData};
use proptest::prelude::*;
use proptest::test_runner::RngSeed;

const HEADER_LEN: usize = 44;

/// PR runs replay the same inputs every time. `PROPTEST_RNG_SEED` still overrides the seed.
fn pinned_config() -> ProptestConfig {
    let mut config = ProptestConfig::default();
    if matches!(config.rng_seed, RngSeed::Random) {
        config.rng_seed = RngSeed::Fixed(0x1A6E_B17E);
    }
    config
}

/// Dimensions of 256 or more do not fit in one byte, which the small generated sizes cannot
/// show: a decoder that narrows either axis loses the shape and the last pixel.
#[test]
fn wide_and_tall_images_keep_shape_and_last_pixel() {
    let wide = ImageData::I16_2D(vec![(0..256).collect()]);
    let tall = ImageData::I16_2D((0..256).map(|row| vec![row]).collect());
    for (image, expected_dimensions) in [(wide, (1, 256, 0)), (tall, (256, 1, 0))] {
        let decoded = imagebytes::decode(&imagebytes::encode(&image, 0, 0, 0)).unwrap();
        assert_eq!(decoded.dimensions(), expected_dimensions);
        let ImageData::I16_2D(rows) = decoded else {
            panic!("decoded as {decoded:?}");
        };
        assert_eq!(rows.last().and_then(|row| row.last()), Some(&255));
    }
}

/// Splits `flat` into `dim1` rows of `dim2` pixels.
fn rows<T: Clone>(flat: &[T], dim1: usize, dim2: usize) -> Vec<Vec<T>> {
    (0..dim1)
        .map(|i| flat[i * dim2..(i + 1) * dim2].to_vec())
        .collect()
}

/// Splits `flat` into `dim1` planes of `dim2` rows of `dim3` pixels.
fn planes<T: Clone>(flat: &[T], dim1: usize, dim2: usize, dim3: usize) -> Vec<Vec<Vec<T>>> {
    (0..dim1)
        .map(|i| rows(&flat[i * dim2 * dim3..(i + 1) * dim2 * dim3], dim2, dim3))
        .collect()
}

/// Any image: one of the six variants, each dimension 0 to 5, random pixels. Every generated
/// image encodes and decodes.
fn any_image() -> impl Strategy<Value = ImageData> {
    (0usize..6, 0usize..6, 0usize..6, 0usize..6).prop_flat_map(|(variant, d1, d2, d3)| {
        let len = if variant < 3 { d1 * d2 } else { d1 * d2 * d3 };
        match variant {
            0 => prop::collection::vec(any::<i16>(), len)
                .prop_map(move |p| ImageData::I16_2D(rows(&p, d1, d2)))
                .boxed(),
            1 => prop::collection::vec(any::<i32>(), len)
                .prop_map(move |p| ImageData::I32_2D(rows(&p, d1, d2)))
                .boxed(),
            2 => prop::collection::vec(any::<f64>(), len)
                .prop_map(move |p| ImageData::F64_2D(rows(&p, d1, d2)))
                .boxed(),
            3 => prop::collection::vec(any::<i16>(), len)
                .prop_map(move |p| ImageData::I16_3D(planes(&p, d1, d2, d3)))
                .boxed(),
            4 => prop::collection::vec(any::<i32>(), len)
                .prop_map(move |p| ImageData::I32_3D(planes(&p, d1, d2, d3)))
                .boxed(),
            _ => prop::collection::vec(any::<f64>(), len)
                .prop_map(move |p| ImageData::F64_3D(planes(&p, d1, d2, d3)))
                .boxed(),
        }
    })
}

/// Variant, dimensions and the pixels as raw bits (so NaN payloads compare), in storage order.
fn shape_and_bits(image: &ImageData) -> (i32, i32, (usize, usize, usize), Vec<u64>) {
    let bits: Vec<u64> = match image {
        ImageData::I16_2D(d) => d
            .iter()
            .flatten()
            .map(|&p| u64::from(p.cast_unsigned()))
            .collect(),
        ImageData::I32_2D(d) => d
            .iter()
            .flatten()
            .map(|&p| u64::from(p.cast_unsigned()))
            .collect(),
        ImageData::F64_2D(d) => d.iter().flatten().map(|p| p.to_bits()).collect(),
        ImageData::I16_3D(d) => d
            .iter()
            .flatten()
            .flatten()
            .map(|&p| u64::from(p.cast_unsigned()))
            .collect(),
        ImageData::I32_3D(d) => d
            .iter()
            .flatten()
            .flatten()
            .map(|&p| u64::from(p.cast_unsigned()))
            .collect(),
        ImageData::F64_3D(d) => d.iter().flatten().flatten().map(|p| p.to_bits()).collect(),
    };
    (image.image_type(), image.rank(), image.dimensions(), bits)
}

proptest! {
    #![proptest_config(pinned_config())]

    /// `decode(encode(x))` is `x` for every element type, rank and size, and the encoded
    /// length is the 44-byte header plus the pixels at their element size.
    #[test]
    fn imagebytes_round_trips(image in any_image(), error_number in any::<i32>(), client in any::<u32>(), server in any::<u32>()) {
        let encoded = imagebytes::encode(&image, error_number, client, server);

        let (image_type, _, (d1, d2, d3), bits) = shape_and_bits(&image);
        let element_size = match image_type { 1 => 2, 2 => 4, _ => 8 };
        prop_assert_eq!(encoded.len(), HEADER_LEN + bits.len() * element_size);
        let _ = (d1, d2, d3);

        let decoded = imagebytes::decode(&encoded).unwrap();
        prop_assert_eq!(shape_and_bits(&decoded), shape_and_bits(&image));
    }

    /// Cutting any bytes off the end of a non-empty image is an error, never a panic.
    #[test]
    fn truncated_imagebytes_is_an_error(image in any_image(), cut in 1usize..16) {
        let encoded = imagebytes::encode(&image, 0, 0, 0);
        prop_assume!(encoded.len() > HEADER_LEN);
        let cut = cut.min(encoded.len() - HEADER_LEN);
        prop_assert!(imagebytes::decode(&encoded[..encoded.len() - cut]).is_err());
    }
}
