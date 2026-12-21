//! Fuzz harnesses. Each `fuzz_*` test first replays a small fixed corpus through its check
//! (so a named target always executes its assertions, and PR runs are deterministic), then
//! runs `bolero::check!` with random iterations off. `cargo bolero test <target>` explores
//! random inputs through the same checks.
#![cfg(feature = "camera")]
// Header fields are i32 on the wire; every value cast here is a u8 or a small sum.
#![allow(clippy::cast_possible_wrap, clippy::cast_possible_truncation)]

use ascom_alpaca_core::camera::image::{imagebytes, ImageData};
use ascom_alpaca_core::types::DeviceType;

const HEADER_LEN: usize = 44;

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

/// Bytes of an `ImageBytes` frame, written field by field (not by the encoder).
fn frame_bytes(header: [i32; 11], padding_to: usize, pixels: &[u8]) -> Vec<u8> {
    let mut bytes: Vec<u8> = header.iter().flat_map(|v| v.to_le_bytes()).collect();
    bytes.resize(padding_to, 0);
    bytes.extend_from_slice(pixels);
    bytes
}

/// Element size in bytes for an `ImageBytes` element type code (1 = i16, 2 = i32, 3 = f64).
fn element_size(image_type: i32) -> usize {
    match image_type {
        1 => 2,
        2 => 4,
        _ => 8,
    }
}

/// The pixels of `image` as little-endian bytes in storage order, read straight from the
/// decoded values (not by the encoder).
fn pixel_bytes(image: &ImageData) -> Vec<u8> {
    match image {
        ImageData::I16_2D(d) => d.iter().flatten().flat_map(|p| p.to_le_bytes()).collect(),
        ImageData::I32_2D(d) => d.iter().flatten().flat_map(|p| p.to_le_bytes()).collect(),
        ImageData::F64_2D(d) => d.iter().flatten().flat_map(|p| p.to_le_bytes()).collect(),
        ImageData::I16_3D(d) => d
            .iter()
            .flatten()
            .flatten()
            .flat_map(|p| p.to_le_bytes())
            .collect(),
        ImageData::I32_3D(d) => d
            .iter()
            .flatten()
            .flatten()
            .flat_map(|p| p.to_le_bytes())
            .collect(),
        ImageData::F64_3D(d) => d
            .iter()
            .flatten()
            .flatten()
            .flat_map(|p| p.to_le_bytes())
            .collect(),
    }
}

/// What `ImageData::dimensions` reports for a header's dimensions: it measures the first
/// row and plane, so a zero in an earlier axis hides the later axes.
fn reported_dimensions(rank: i32, (d1, d2, d3): (usize, usize, usize)) -> (usize, usize, usize) {
    match (rank, d1, d2) {
        (_, 0, _) => (0, 0, 0),
        (2, _, _) => (d1, d2, 0),
        (_, _, 0) => (d1, 0, 0),
        _ => (d1, d2, d3),
    }
}

/// A well-formed frame: dimensions 1 to 6 (so the pixels are never empty), pixel bytes
/// cycled from `body`. `decode` must accept it.
#[derive(Debug, Clone, bolero::TypeGenerator)]
struct ValidFrame {
    image_type: u8,
    rank: u8,
    dim1: u8,
    dim2: u8,
    dim3: u8,
    body: Vec<u8>,
}

/// Invariant: `decode` returns `Ok` for a well-formed frame, with the dimensions and the
/// pixel payload the frame carries; the same frame with any bytes cut off the end is `Err`.
fn check_valid_frame(f: &ValidFrame) {
    let image_type = i32::from(f.image_type % 3) + 1;
    let rank = i32::from(f.rank % 2) + 2;
    let dims = (
        usize::from(f.dim1 % 6) + 1,
        usize::from(f.dim2 % 6) + 1,
        usize::from(f.dim3 % 6) + 1,
    );
    let count = if rank == 3 {
        dims.0 * dims.1 * dims.2
    } else {
        dims.0 * dims.1
    };
    let body: &[u8] = if f.body.is_empty() { &[7] } else { &f.body };
    let payload: Vec<u8> = body
        .iter()
        .copied()
        .cycle()
        .take(count * element_size(image_type))
        .collect();
    let bytes = frame_bytes(
        [
            1,
            0,
            0,
            0,
            HEADER_LEN as i32,
            image_type,
            image_type,
            rank,
            dims.0 as i32,
            dims.1 as i32,
            // Rank two writes zero in the third dimension slot.
            if rank == 3 { dims.2 as i32 } else { 0 },
        ],
        HEADER_LEN,
        &payload,
    );

    let image = imagebytes::decode(&bytes).expect("a well-formed frame must decode");
    assert_eq!(image.image_type(), image_type);
    assert_eq!(image.rank(), rank);
    assert_eq!(image.dimensions(), reported_dimensions(rank, dims));
    assert_eq!(pixel_bytes(&image), payload);

    for cut in 1..=payload.len().min(3) {
        assert!(
            imagebytes::decode(&bytes[..bytes.len() - cut]).is_err(),
            "{cut} bytes cut off must fail"
        );
    }
}

/// A header with every field free, but dimensions kept small (a decoder allocates
/// `dim1 * dim2 * dim3` pixels before it reads them, so unbounded dimensions are an
/// allocation test, not a parser test). Pixel bytes are cycled from `body` to the length
/// the header asks for, so well-formed images are reached; `cut` then truncates some inputs.
#[derive(Debug, Clone, bolero::TypeGenerator)]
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

/// Invariant: `decode` never panics. When it accepts a frame, it describes the type, rank
/// and dimensions the header gave, and holds the pixel bytes that were read.
fn check_arbitrary_frame(f: &Frame) {
    let dims = (
        usize::from(f.dim1 % 6),
        usize::from(f.dim2 % 6),
        usize::from(f.dim3 % 6),
    );
    let data_start = HEADER_LEN + usize::from(f.data_start % 4);
    let image_type = i32::from(f.image_type % 5);
    let rank = i32::from(f.rank % 4);
    let element = if (1..=3).contains(&image_type) {
        element_size(image_type)
    } else {
        4
    };
    let count = if rank == 3 {
        dims.0 * dims.1 * dims.2
    } else {
        dims.0 * dims.1
    };
    let pixels = count * element;

    let mut payload: Vec<u8> = if f.body.is_empty() {
        Vec::new()
    } else {
        f.body.iter().copied().cycle().take(pixels).collect()
    };
    payload.truncate(payload.len().saturating_sub(usize::from(f.cut % 3)));
    let bytes = frame_bytes(
        [
            f.version,
            f.error_number,
            f.client_tx as i32,
            f.server_tx as i32,
            data_start as i32,
            image_type,
            f.transmission_type,
            rank,
            dims.0 as i32,
            dims.1 as i32,
            dims.2 as i32,
        ],
        data_start,
        &payload,
    );

    if let Ok(image) = imagebytes::decode(&bytes) {
        assert_eq!(image.image_type(), image_type);
        assert_eq!(image.rank(), rank);
        assert_eq!(image.dimensions(), reported_dimensions(rank, dims));
        assert_eq!(pixel_bytes(&image), bytes[data_start..data_start + pixels]);
    }
}

/// A path built from a known path (or none), changed in one of several ways, so near-misses
/// of real paths are reached as often as exact ones.
#[derive(Debug, Clone, bolero::TypeGenerator)]
struct PathInput {
    pick: u8,
    edit: u8,
    text: String,
}

impl PathInput {
    fn path(&self) -> String {
        let Some((known, _)) = PATHS.get(usize::from(self.pick)) else {
            return self.text.clone();
        };
        match self.edit % 5 {
            0 | 1 => (*known).to_string(),
            2 => format!("{known}{}", self.text),
            3 => format!("{}{known}", self.text),
            _ => known.to_uppercase(),
        }
    }
}

/// Invariant: `from_path` returns exactly what the independent path table says: the device
/// type for one of the ten paths, `None` for anything else.
fn check_path(path: &str) {
    let expected = PATHS
        .iter()
        .find(|(known, _)| *known == path)
        .map(|&(_, device_type)| device_type);
    assert_eq!(DeviceType::from_path(path), expected, "from_path({path:?})");
}

/// Fixed inputs replayed on every run. They include well-formed frames of every element
/// type and rank with distinct dimensions, so a decoder that always errs fails here.
fn fixed_valid_frames() -> Vec<ValidFrame> {
    let mut frames = Vec::new();
    for image_type in 0..3 {
        for rank in 0..2 {
            frames.push(ValidFrame {
                image_type,
                rank,
                dim1: 1,
                dim2: 2,
                dim3: 4,
                body: (1..=64).collect(),
            });
        }
    }
    frames.push(ValidFrame {
        image_type: 0,
        rank: 0,
        dim1: 5,
        dim2: 0,
        dim3: 0,
        body: Vec::new(),
    });
    frames
}

fn fixed_arbitrary_frames() -> Vec<Frame> {
    let mut frames = Vec::new();
    for data_start in 0..4 {
        for image_type in 0..5 {
            for rank in 0..4 {
                for cut in 0..3 {
                    frames.push(Frame {
                        version: 1,
                        error_number: 0,
                        client_tx: 3,
                        server_tx: 4,
                        data_start,
                        image_type,
                        transmission_type: i32::from(image_type),
                        rank,
                        dim1: 2,
                        dim2: 3,
                        dim3: 4,
                        body: (1..=48).collect(),
                        cut,
                    });
                }
            }
        }
    }
    frames
}

fn fixed_path_inputs() -> Vec<String> {
    let mut paths = Vec::new();
    for pick in 0..=10u8 {
        for edit in 0..5u8 {
            paths.push(
                PathInput {
                    pick,
                    edit,
                    text: "x/".into(),
                }
                .path(),
            );
        }
    }
    paths.extend(["", "camera/0", "Camera", "filter_wheel", "focus", "cameras"].map(String::from));
    paths
}

/// Random exploration is off in PR runs (`with_iterations(0)`); run `cargo bolero test`
/// to explore.
#[test]
fn fuzz_imagebytes_valid_frame() {
    let frames = fixed_valid_frames();
    assert_eq!(frames.len(), 7);
    for frame in &frames {
        check_valid_frame(frame);
    }
    bolero::check!()
        .with_type::<ValidFrame>()
        .with_iterations(0)
        .for_each(check_valid_frame);
}

#[test]
fn fuzz_imagebytes_decode() {
    let frames = fixed_arbitrary_frames();
    assert_eq!(frames.len(), 240);
    for frame in &frames {
        check_arbitrary_frame(frame);
    }
    bolero::check!()
        .with_type::<Frame>()
        .with_iterations(0)
        .for_each(check_arbitrary_frame);
}

#[test]
fn fuzz_device_type_from_path() {
    for (path, device_type) in PATHS {
        assert_eq!(DeviceType::from_path(path), Some(device_type));
    }
    let paths = fixed_path_inputs();
    assert_eq!(paths.len(), 61);
    for path in &paths {
        check_path(path);
    }
    bolero::check!()
        .with_type::<PathInput>()
        .with_iterations(0)
        .for_each(|input| check_path(&input.path()));
}
