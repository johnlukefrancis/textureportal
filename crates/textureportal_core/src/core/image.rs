// Path: crates/textureportal_core/src/core/image.rs
// Description: Image types and pixel utilities.

#[derive(Clone, Debug)]
pub struct FloatImage {
    width: usize,
    height: usize,
    data: Vec<f32>,
}

impl FloatImage {
    pub fn new(width: usize, height: usize, fill: f32) -> Self {
        Self {
            width,
            height,
            data: vec![fill; width * height],
        }
    }

    pub fn from_fn<F>(width: usize, height: usize, mut f: F) -> Self
    where
        F: FnMut(usize, usize) -> f32,
    {
        let mut data = Vec::with_capacity(width * height);
        for y in 0..height {
            for x in 0..width {
                data.push(f(x, y));
            }
        }
        Self {
            width,
            height,
            data,
        }
    }

    pub fn from_par_fn<F>(width: usize, height: usize, f: F) -> Self
    where
        F: Fn(usize, usize) -> f32 + Sync,
    {
        let mut image = Self::new(width, height, 0.0);
        let row_len = width;
        {
            use rayon::prelude::*;
            image
                .data_mut()
                .par_chunks_mut(row_len)
                .enumerate()
                .for_each(|(y, row)| {
                    for (x, value) in row.iter_mut().enumerate() {
                        *value = f(x, y);
                    }
                });
        }
        image
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub fn get(&self, x: usize, y: usize) -> f32 {
        self.data[y * self.width + x]
    }

    pub fn set(&mut self, x: usize, y: usize, value: f32) {
        self.data[y * self.width + x] = value;
    }

    pub fn data(&self) -> &[f32] {
        &self.data
    }

    pub fn data_mut(&mut self) -> &mut [f32] {
        &mut self.data
    }

    pub fn from_vec(
        width: usize,
        height: usize,
        data: Vec<f32>,
    ) -> Result<Self, crate::io::error::TexturePortalError> {
        let expected = width * height;
        if data.len() != expected {
            return Err(crate::io::error::TexturePortalError::DimensionMismatch(
                format!("FloatImage expected {expected} values, got {}", data.len()),
            ));
        }
        Ok(Self {
            width,
            height,
            data,
        })
    }
}

#[derive(Clone, Debug)]
pub struct RgbImage {
    width: usize,
    height: usize,
    data: Vec<f32>,
}

impl RgbImage {
    pub fn new(width: usize, height: usize, fill: [f32; 3]) -> Self {
        let mut data = Vec::with_capacity(width * height * 3);
        for _ in 0..(width * height) {
            data.extend_from_slice(&fill);
        }
        Self {
            width,
            height,
            data,
        }
    }

    pub fn from_fn<F>(width: usize, height: usize, mut f: F) -> Self
    where
        F: FnMut(usize, usize) -> [f32; 3],
    {
        let mut data = Vec::with_capacity(width * height * 3);
        for y in 0..height {
            for x in 0..width {
                data.extend_from_slice(&f(x, y));
            }
        }
        Self {
            width,
            height,
            data,
        }
    }

    pub fn from_par_fn<F>(width: usize, height: usize, f: F) -> Self
    where
        F: Fn(usize, usize) -> [f32; 3] + Sync,
    {
        let mut image = Self::new(width, height, [0.0, 0.0, 0.0]);
        let row_len = width * 3;
        {
            use rayon::prelude::*;
            image
                .data_mut()
                .par_chunks_mut(row_len)
                .enumerate()
                .for_each(|(y, row)| {
                    for x in 0..width {
                        let idx = x * 3;
                        let rgb = f(x, y);
                        row[idx] = rgb[0];
                        row[idx + 1] = rgb[1];
                        row[idx + 2] = rgb[2];
                    }
                });
        }
        image
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub fn get(&self, x: usize, y: usize) -> [f32; 3] {
        let idx = (y * self.width + x) * 3;
        [self.data[idx], self.data[idx + 1], self.data[idx + 2]]
    }

    pub fn set(&mut self, x: usize, y: usize, value: [f32; 3]) {
        let idx = (y * self.width + x) * 3;
        self.data[idx] = value[0];
        self.data[idx + 1] = value[1];
        self.data[idx + 2] = value[2];
    }

    pub fn data(&self) -> &[f32] {
        &self.data
    }

    pub fn data_mut(&mut self) -> &mut [f32] {
        &mut self.data
    }

    pub fn from_vec(
        width: usize,
        height: usize,
        data: Vec<f32>,
    ) -> Result<Self, crate::io::error::TexturePortalError> {
        let expected = width * height * 3;
        if data.len() != expected {
            return Err(crate::io::error::TexturePortalError::DimensionMismatch(
                format!("RgbImage expected {expected} values, got {}", data.len()),
            ));
        }
        Ok(Self {
            width,
            height,
            data,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{FloatImage, RgbImage};
    use crate::io::error::TexturePortalError;

    #[test]
    fn float_image_from_vec_accepts_correct_length() {
        let img = FloatImage::from_vec(2, 2, vec![0.0; 4]).expect("image");
        assert_eq!(img.width(), 2);
        assert_eq!(img.height(), 2);
    }

    #[test]
    fn float_image_from_vec_rejects_wrong_length() {
        let err = FloatImage::from_vec(2, 2, vec![0.0; 3]).unwrap_err();
        match err {
            TexturePortalError::DimensionMismatch(message) => {
                assert!(message.contains("expected 4"));
                assert!(message.contains("got 3"));
            }
            _ => panic!("expected DimensionMismatch"),
        }
    }

    #[test]
    fn rgb_image_from_vec_accepts_correct_length() {
        let img = RgbImage::from_vec(2, 1, vec![0.0; 6]).expect("image");
        assert_eq!(img.width(), 2);
        assert_eq!(img.height(), 1);
    }

    #[test]
    fn rgb_image_from_vec_rejects_wrong_length() {
        let err = RgbImage::from_vec(2, 1, vec![0.0; 5]).unwrap_err();
        match err {
            TexturePortalError::DimensionMismatch(message) => {
                assert!(message.contains("expected 6"));
                assert!(message.contains("got 5"));
            }
            _ => panic!("expected DimensionMismatch"),
        }
    }
}
