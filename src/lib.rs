#![cfg_attr(not(any(test, feature = "export-abi")), no_main)]
extern crate alloc;

use alloc::vec::Vec;
use stylus_sdk::prelude::*;

sol_storage! {
    #[entrypoint]
    pub struct ImageProcessor {
    }
}

#[public]
impl ImageProcessor {
    /// Apply Sobel edge detection filter
    pub fn sobel(&self, image: Vec<u8>, width: u32, height: u32) -> Result<Vec<u8>, Vec<u8>> {
        let w = width as usize;
        let h = height as usize;
        if image.len() != w * h {
            return Err(b"Invalid dimensions".to_vec());
        }

        let mut output = alloc::vec![0u8; w * h];

        for y in 1..h - 1 {
            for x in 1..w - 1 {
                let idx = |cx: i32, cy: i32| ((y as i32 + cy) as usize * w + (x as i32 + cx) as usize);

                let gx: i32 = -1 * image[idx(-1, -1)] as i32
                    + 1 * image[idx(1, -1)] as i32
                    + -2 * image[idx(-1, 0)] as i32
                    + 2 * image[idx(1, 0)] as i32
                    + -1 * image[idx(-1, 1)] as i32
                    + 1 * image[idx(1, 1)] as i32;

                let gy: i32 = -1 * image[idx(-1, -1)] as i32
                    + -2 * image[idx(0, -1)] as i32
                    + -1 * image[idx(1, -1)] as i32
                    + 1 * image[idx(-1, 1)] as i32
                    + 2 * image[idx(0, 1)] as i32
                    + 1 * image[idx(1, 1)] as i32;

                let mag = (gx.abs() + gy.abs()).min(255) as u8;
                output[y * w + x] = mag;
            }
        }
        Ok(output)
    }

    /// Apply box blur (3x3 average)
    pub fn blur(&self, image: Vec<u8>, width: u32, height: u32) -> Result<Vec<u8>, Vec<u8>> {
        let w = width as usize;
        let h = height as usize;
        if image.len() != w * h {
            return Err(b"Invalid dimensions".to_vec());
        }

        let mut output = image.clone();

        for y in 1..h - 1 {
            for x in 1..w - 1 {
                let mut sum: u32 = 0;
                for dy in -1i32..=1 {
                    for dx in -1i32..=1 {
                        let idx = (y as i32 + dy) as usize * w + (x as i32 + dx) as usize;
                        sum += image[idx] as u32;
                    }
                }
                output[y * w + x] = (sum / 9) as u8;
            }
        }
        Ok(output)
    }

    /// Apply sharpen filter
    pub fn sharpen(&self, image: Vec<u8>, width: u32, height: u32) -> Result<Vec<u8>, Vec<u8>> {
        let w = width as usize;
        let h = height as usize;
        if image.len() != w * h {
            return Err(b"Invalid dimensions".to_vec());
        }

        // Sharpen kernel:
        //  0 -1  0
        // -1  5 -1
        //  0 -1  0
        let mut output = image.clone();

        for y in 1..h - 1 {
            for x in 1..w - 1 {
                let idx = |cx: i32, cy: i32| ((y as i32 + cy) as usize * w + (x as i32 + cx) as usize);

                let val: i32 = -1 * image[idx(0, -1)] as i32
                    + -1 * image[idx(-1, 0)] as i32
                    + 5 * image[idx(0, 0)] as i32
                    + -1 * image[idx(1, 0)] as i32
                    + -1 * image[idx(0, 1)] as i32;

                output[y * w + x] = val.clamp(0, 255) as u8;
            }
        }
        Ok(output)
    }

    /// Apply emboss filter
    pub fn emboss(&self, image: Vec<u8>, width: u32, height: u32) -> Result<Vec<u8>, Vec<u8>> {
        let w = width as usize;
        let h = height as usize;
        if image.len() != w * h {
            return Err(b"Invalid dimensions".to_vec());
        }

        // Emboss kernel:
        // -2 -1  0
        // -1  1  1
        //  0  1  2
        let mut output = alloc::vec![128u8; w * h];

        for y in 1..h - 1 {
            for x in 1..w - 1 {
                let idx = |cx: i32, cy: i32| ((y as i32 + cy) as usize * w + (x as i32 + cx) as usize);

                let val: i32 = -2 * image[idx(-1, -1)] as i32
                    + -1 * image[idx(0, -1)] as i32
                    + -1 * image[idx(-1, 0)] as i32
                    + 1 * image[idx(0, 0)] as i32
                    + 1 * image[idx(1, 0)] as i32
                    + 1 * image[idx(0, 1)] as i32
                    + 2 * image[idx(1, 1)] as i32;

                output[y * w + x] = (val + 128).clamp(0, 255) as u8;
            }
        }
        Ok(output)
    }

    /// Invert colors
    pub fn invert(&self, image: Vec<u8>, _width: u32, _height: u32) -> Result<Vec<u8>, Vec<u8>> {
        let mut output = image.clone();
        for i in 0..output.len() {
            output[i] = 255 - output[i];
        }
        Ok(output)
    }

    /// Adjust brightness (-128 to +127)
    pub fn brightness(&self, image: Vec<u8>, _width: u32, _height: u32, amount: i8) -> Result<Vec<u8>, Vec<u8>> {
        let mut output = image.clone();
        let adj = amount as i32;
        for i in 0..output.len() {
            output[i] = (output[i] as i32 + adj).clamp(0, 255) as u8;
        }
        Ok(output)
    }

    /// Adjust contrast (factor 0-255, 128 = no change)
    pub fn contrast(&self, image: Vec<u8>, _width: u32, _height: u32, factor: u8) -> Result<Vec<u8>, Vec<u8>> {
        let mut output = image.clone();
        // Use fixed-point math: factor 128 = 1.0x, 255 = ~2x, 64 = 0.5x
        let f = factor as i32;
        for i in 0..output.len() {
            let val = image[i] as i32 - 128;
            let adjusted = ((val * f) >> 7) + 128;
            output[i] = adjusted.clamp(0, 255) as u8;
        }
        Ok(output)
    }

    /// Apply Gaussian blur (5x5)
    pub fn gaussian_blur(&self, image: Vec<u8>, width: u32, height: u32) -> Result<Vec<u8>, Vec<u8>> {
        let w = width as usize;
        let h = height as usize;
        if image.len() != w * h {
            return Err(b"Invalid dimensions".to_vec());
        }

        // 5x5 Gaussian kernel (approximation, sum = 256 for integer math)
        let kernel: [[u32; 5]; 5] = [
            [1, 4, 6, 4, 1],
            [4, 16, 24, 16, 4],
            [6, 24, 36, 24, 6],
            [4, 16, 24, 16, 4],
            [1, 4, 6, 4, 1],
        ];

        let mut output = image.clone();

        for y in 2..h - 2 {
            for x in 2..w - 2 {
                let mut sum: u32 = 0;
                for ky in 0..5 {
                    for kx in 0..5 {
                        let px = (x as i32 + kx as i32 - 2) as usize;
                        let py = (y as i32 + ky as i32 - 2) as usize;
                        sum += image[py * w + px] as u32 * kernel[ky][kx];
                    }
                }
                output[y * w + x] = (sum / 256) as u8;
            }
        }
        Ok(output)
    }

    /// Apply sepia tone effect
    pub fn sepia(&self, image: Vec<u8>, _width: u32, _height: u32) -> Result<Vec<u8>, Vec<u8>> {
        // For grayscale input, apply a brownish tint by adjusting intensity
        let mut output = image.clone();
        for i in 0..output.len() {
            // Sepia approximation: multiply by 230/256 (~0.9)
            let sepia = (image[i] as i32 * 230) >> 8;
            output[i] = sepia.clamp(0, 255) as u8;
        }
        Ok(output)
    }

    /// Threshold filter (convert to binary black/white)
    pub fn threshold(&self, image: Vec<u8>, _width: u32, _height: u32, thresh: u8) -> Result<Vec<u8>, Vec<u8>> {
        let mut output = image.clone();
        for i in 0..output.len() {
            output[i] = if image[i] > thresh { 255 } else { 0 };
        }
        Ok(output)
    }

    /// Apply all filters and return combined result showing Stylus power
    pub fn showcase(&self, image: Vec<u8>, width: u32, height: u32) -> Result<Vec<u8>, Vec<u8>> {
        // Chain multiple filters: blur -> sharpen -> sobel
        let blurred = self.blur(image, width, height)?;
        let sharpened = self.sharpen(blurred, width, height)?;
        let edges = self.sobel(sharpened, width, height)?;
        Ok(edges)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use stylus_sdk::testing::*;

    #[test]
    fn test_invert() {
        let vm = TestVM::default();
        let processor = ImageProcessor::from(&vm);
        let image = vec![0, 128, 255];
        let result = processor.invert(image, 3, 1).unwrap();
        assert_eq!(result, vec![255, 127, 0]);
    }

    #[test]
    fn test_blur() {
        let vm = TestVM::default();
        let processor = ImageProcessor::from(&vm);
        let image = vec![
            0, 0, 0,
            0, 255, 0,
            0, 0, 0,
        ];
        let result = processor.blur(image, 3, 3).unwrap();
        // Center pixel should be average: 255/9 = 28
        assert_eq!(result[4], 28);
    }

    #[test]
    fn test_threshold() {
        let vm = TestVM::default();
        let processor = ImageProcessor::from(&vm);
        let image = vec![100, 128, 150, 200];
        let result = processor.threshold(image, 4, 1, 128).unwrap();
        assert_eq!(result, vec![0, 0, 255, 255]);
    }
}
