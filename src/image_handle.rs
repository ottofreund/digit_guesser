use image::*;
use show_image::{create_window, ImageInfo, ImageView};

use crate::showable::Showable;

pub struct ImageHandle {
    pub byte_vec: Vec<u8>,
    pub start_byte: usize
}

impl ImageHandle {

    pub fn at_idx(&self, i: usize) -> &[u8] {
        return &self.byte_vec[(self.start_byte + i * 784)..(self.start_byte + (i + 1) * 784)];
    }

}

impl Showable for ImageHandle {

    fn to_img_buff(&self, i: usize) -> ImageBuffer<Luma<u8>, Vec<u8>> {
        let img_data:Vec<u8>  = self.at_idx(i).to_vec();
        let img: ImageBuffer<Luma<u8>, Vec<u8>> = image::GrayImage::from_raw(28, 28, img_data).expect("raw data invalid");
        return img
    }
    
}