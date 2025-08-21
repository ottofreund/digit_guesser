use image::*;
pub trait Showable {
    fn to_img_buff(&self, i: usize) -> ImageBuffer<Luma<u8>, Vec<u8>>;
}