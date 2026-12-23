use serde::{Deserialize, Serialize};

/// Pixel data for an image array.
///
/// Supports 2D (monochrome) and 3D (color) arrays in three element types:
/// `i16`, `i32`, and `f64`.
#[derive(Debug, Clone)]
pub enum ImageData {
    /// 2D monochrome image with 16-bit signed pixels.
    I16_2D(Vec<Vec<i16>>),
    /// 2D monochrome image with 32-bit signed pixels.
    I32_2D(Vec<Vec<i32>>),
    /// 2D monochrome image with 64-bit float pixels.
    F64_2D(Vec<Vec<f64>>),
    /// 3D color image with 16-bit signed pixels (plane/row/col).
    I16_3D(Vec<Vec<Vec<i16>>>),
    /// 3D color image with 32-bit signed pixels (plane/row/col).
    I32_3D(Vec<Vec<Vec<i32>>>),
    /// 3D color image with 64-bit float pixels (plane/row/col).
    F64_3D(Vec<Vec<Vec<f64>>>),
}

/// Image array with metadata, supporting both JSON and `ImageBytes` encoding.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct ImageArrayResponse {
    /// 1 = i16, 2 = i32, 3 = f64
    #[serde(rename = "Type")]
    pub image_type: i32,
    /// 2 = monochrome, 3 = color
    pub rank: i32,
    /// The image data as nested arrays.
    pub value: serde_json::Value,
}

impl ImageData {
    /// Returns the ASCOM image element type code.
    pub const fn image_type(&self) -> i32 {
        match self {
            Self::I16_2D(_) | Self::I16_3D(_) => 1,
            Self::I32_2D(_) | Self::I32_3D(_) => 2,
            Self::F64_2D(_) | Self::F64_3D(_) => 3,
        }
    }

    /// Returns the rank (2 = monochrome, 3 = color).
    pub const fn rank(&self) -> i32 {
        match self {
            Self::I16_2D(_) | Self::I32_2D(_) | Self::F64_2D(_) => 2,
            Self::I16_3D(_) | Self::I32_3D(_) | Self::F64_3D(_) => 3,
        }
    }

    /// Converts to a JSON value for the response.
    pub fn to_json_value(&self) -> serde_json::Value {
        match self {
            Self::I16_2D(data) => serde_json::to_value(data).unwrap_or_default(),
            Self::I32_2D(data) => serde_json::to_value(data).unwrap_or_default(),
            Self::F64_2D(data) => serde_json::to_value(data).unwrap_or_default(),
            Self::I16_3D(data) => serde_json::to_value(data).unwrap_or_default(),
            Self::I32_3D(data) => serde_json::to_value(data).unwrap_or_default(),
            Self::F64_3D(data) => serde_json::to_value(data).unwrap_or_default(),
        }
    }

    /// Creates an `ImageArrayResponse` from this data.
    pub fn to_response(&self) -> ImageArrayResponse {
        ImageArrayResponse {
            image_type: self.image_type(),
            rank: self.rank(),
            value: self.to_json_value(),
        }
    }

    /// Returns the dimensions of the image.
    pub fn dimensions(&self) -> (usize, usize, usize) {
        match self {
            Self::I16_2D(data) => (data.len(), data.first().map_or(0, std::vec::Vec::len), 0),
            Self::I32_2D(data) => (data.len(), data.first().map_or(0, std::vec::Vec::len), 0),
            Self::F64_2D(data) => (data.len(), data.first().map_or(0, std::vec::Vec::len), 0),
            Self::I16_3D(data) => (
                data.len(),
                data.first().map_or(0, std::vec::Vec::len),
                data.first()
                    .and_then(|p| p.first())
                    .map_or(0, std::vec::Vec::len),
            ),
            Self::I32_3D(data) => (
                data.len(),
                data.first().map_or(0, std::vec::Vec::len),
                data.first()
                    .and_then(|p| p.first())
                    .map_or(0, std::vec::Vec::len),
            ),
            Self::F64_3D(data) => (
                data.len(),
                data.first().map_or(0, std::vec::Vec::len),
                data.first()
                    .and_then(|p| p.first())
                    .map_or(0, std::vec::Vec::len),
            ),
        }
    }
}

/// `ImageBytes` binary format header constants.
pub mod imagebytes {
    /// Current metadata version.
    pub const METADATA_VERSION: i32 = 1;

    /// A pixel element type with a little-endian wire encoding.
    trait Pixel: Copy + Default {
        /// Encoded size in bytes.
        const SIZE: usize;

        fn write_le(self, buf: &mut Vec<u8>);

        /// Decodes from exactly `SIZE` bytes.
        fn read_le(bytes: &[u8]) -> Option<Self>;
    }

    macro_rules! impl_pixel {
        ($($ty:ty),*) => {$(
            impl Pixel for $ty {
                const SIZE: usize = std::mem::size_of::<$ty>();

                fn write_le(self, buf: &mut Vec<u8>) {
                    buf.extend_from_slice(&self.to_le_bytes());
                }

                fn read_le(bytes: &[u8]) -> Option<Self> {
                    bytes.try_into().ok().map(<$ty>::from_le_bytes)
                }
            }
        )*};
    }

    impl_pixel!(i16, i32, f64);

    fn write_pixels_2d<T: Pixel>(buf: &mut Vec<u8>, rows: &[Vec<T>]) {
        for &pixel in rows.iter().flatten() {
            pixel.write_le(buf);
        }
    }

    fn write_pixels_3d<T: Pixel>(buf: &mut Vec<u8>, planes: &[Vec<Vec<T>>]) {
        for plane in planes {
            write_pixels_2d(buf, plane);
        }
    }

    fn read_pixel<T: Pixel>(pixel_data: &[u8], index: usize) -> Result<T, String> {
        let offset = index * T::SIZE;
        pixel_data
            .get(offset..offset + T::SIZE)
            .and_then(T::read_le)
            .ok_or_else(|| format!("ImageBytes: pixel data truncated at offset {offset}"))
    }

    fn read_pixels_2d<T: Pixel>(
        pixel_data: &[u8],
        dim1: usize,
        dim2: usize,
    ) -> Result<Vec<Vec<T>>, String> {
        let mut data = vec![vec![T::default(); dim2]; dim1];
        for (i, row) in data.iter_mut().enumerate() {
            for (j, pixel) in row.iter_mut().enumerate() {
                *pixel = read_pixel(pixel_data, i * dim2 + j)?;
            }
        }
        Ok(data)
    }

    fn read_pixels_3d<T: Pixel>(
        pixel_data: &[u8],
        dim1: usize,
        dim2: usize,
        dim3: usize,
    ) -> Result<Vec<Vec<Vec<T>>>, String> {
        let mut data = vec![vec![vec![T::default(); dim3]; dim2]; dim1];
        for (i, plane) in data.iter_mut().enumerate() {
            for (j, row) in plane.iter_mut().enumerate() {
                for (k, pixel) in row.iter_mut().enumerate() {
                    *pixel = read_pixel(pixel_data, i * dim2 * dim3 + j * dim3 + k)?;
                }
            }
        }
        Ok(data)
    }

    /// Serializes image data to the `ImageBytes` binary format.
    ///
    /// Format: metadata header + raw pixel data in little-endian byte order.
    #[allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap)]
    // Image dimensions are always within i32 range per the ASCOM ImageBytes spec.
    pub fn encode(
        data: &super::ImageData,
        error_number: i32,
        client_transaction_id: u32,
        server_transaction_id: u32,
    ) -> Vec<u8> {
        let (dim1, dim2, dim3) = data.dimensions();
        let image_type = data.image_type();
        let rank = data.rank();

        // Calculate data start offset (header size)
        // Header: metadata_version(4) + error_number(4) + client_tx(4) + server_tx(4)
        //       + data_start(4) + image_element_type(4) + transmission_element_type(4)
        //       + rank(4) + dim1(4) + dim2(4) + dim3(4) = 44 bytes
        let data_start: i32 = 44;

        let mut buf = Vec::new();

        // Header
        buf.extend_from_slice(&METADATA_VERSION.to_le_bytes());
        buf.extend_from_slice(&error_number.to_le_bytes());
        buf.extend_from_slice(&client_transaction_id.to_le_bytes());
        buf.extend_from_slice(&server_transaction_id.to_le_bytes());
        buf.extend_from_slice(&data_start.to_le_bytes());
        buf.extend_from_slice(&image_type.to_le_bytes());
        buf.extend_from_slice(&image_type.to_le_bytes()); // transmission type = image type
        buf.extend_from_slice(&rank.to_le_bytes());
        buf.extend_from_slice(&(dim1 as i32).to_le_bytes());
        buf.extend_from_slice(&(dim2 as i32).to_le_bytes());
        buf.extend_from_slice(&(dim3 as i32).to_le_bytes());

        // Pixel data
        match data {
            super::ImageData::I16_2D(rows) => write_pixels_2d(&mut buf, rows),
            super::ImageData::I32_2D(rows) => write_pixels_2d(&mut buf, rows),
            super::ImageData::F64_2D(rows) => write_pixels_2d(&mut buf, rows),
            super::ImageData::I16_3D(planes) => write_pixels_3d(&mut buf, planes),
            super::ImageData::I32_3D(planes) => write_pixels_3d(&mut buf, planes),
            super::ImageData::F64_3D(planes) => write_pixels_3d(&mut buf, planes),
        }

        buf
    }

    fn read_i32(bytes: &[u8], offset: usize) -> Result<i32, String> {
        bytes
            .get(offset..offset + 4)
            .and_then(|s| s.try_into().ok())
            .map(i32::from_le_bytes)
            .ok_or_else(|| format!("ImageBytes: truncated at offset {offset}"))
    }

    fn read_u32(bytes: &[u8], offset: usize) -> Result<u32, String> {
        bytes
            .get(offset..offset + 4)
            .and_then(|s| s.try_into().ok())
            .map(u32::from_le_bytes)
            .ok_or_else(|| format!("ImageBytes: truncated at offset {offset}"))
    }

    /// Decodes `ImageBytes` binary format back into `ImageData`.
    #[allow(clippy::cast_sign_loss)]
    // ImageBytes header fields are i32 per spec but represent non-negative dimensions.
    pub fn decode(bytes: &[u8]) -> Result<super::ImageData, String> {
        if bytes.len() < 44 {
            return Err("ImageBytes header too short".into());
        }

        let _metadata_version = read_i32(bytes, 0)?;
        let _error_number = read_i32(bytes, 4)?;
        let _client_tx = read_u32(bytes, 8)?;
        let _server_tx = read_u32(bytes, 12)?;
        let data_start = read_i32(bytes, 16)? as usize;
        let image_type = read_i32(bytes, 20)?;
        let _transmission_type = read_i32(bytes, 24)?;
        let rank = read_i32(bytes, 28)?;
        let dim1 = read_i32(bytes, 32)? as usize;
        let dim2 = read_i32(bytes, 36)? as usize;
        let dim3 = read_i32(bytes, 40)? as usize;

        let pixel_data = bytes
            .get(data_start..)
            .ok_or_else(|| format!("ImageBytes: data_start {data_start} beyond buffer"))?;

        match (image_type, rank) {
            (1, 2) => read_pixels_2d(pixel_data, dim1, dim2).map(super::ImageData::I16_2D),
            (2, 2) => read_pixels_2d(pixel_data, dim1, dim2).map(super::ImageData::I32_2D),
            (3, 2) => read_pixels_2d(pixel_data, dim1, dim2).map(super::ImageData::F64_2D),
            (1, 3) => read_pixels_3d(pixel_data, dim1, dim2, dim3).map(super::ImageData::I16_3D),
            (2, 3) => read_pixels_3d(pixel_data, dim1, dim2, dim3).map(super::ImageData::I32_3D),
            (3, 3) => read_pixels_3d(pixel_data, dim1, dim2, dim3).map(super::ImageData::F64_3D),
            _ => Err(format!("unsupported image type {image_type} rank {rank}")),
        }
    }
}
