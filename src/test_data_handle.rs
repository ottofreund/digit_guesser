use crate::showable::Showable;


pub struct TestDataHandle {
    pub byte_vecs: Vec<Vec<u8>>,
    pub labels: Vec<u8>,
    pub img_b_width: u32
}

impl TestDataHandle {

    pub fn at_idx(&self, i: usize) -> &Vec<u8> {
        let img_bytes_ref = &self.byte_vecs[i];
        return img_bytes_ref
    }

    pub fn label_at(&self, i: usize) -> u8 {
        return self.labels[i];
    }
    
}

impl Showable for TestDataHandle {
    fn to_img_buff(&self, i: usize) -> image::ImageBuffer<image::Luma<u8>, Vec<u8>> {
        let img_data = self.at_idx(i);
        let img = image::GrayImage::from_raw(28, 28, img_data.to_vec()).expect("raw data invalid");
        return img
    }
}