use std::{fs, path::{Path, PathBuf}};
use crate::test_data_handle::TestDataHandle;
use crate::constants::SIDE;
use png;
use image::*;
use std::fs::*;

pub struct TestLoader {
    pub path: PathBuf
}

impl TestLoader {
    
    pub fn new(rel_path: &PathBuf) -> Self {
        let mut full_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        full_path.push(rel_path.clone());
        return Self {
            path: full_path
        }
    }

    pub fn get_test_data_handle(&self) -> TestDataHandle {
        let tuple: (Vec<Vec<u8>>, Vec<u8>) = self.load_bytes_labels().unwrap();
        return TestDataHandle {
            byte_vecs: tuple.0,
            labels: tuple.1,
            img_b_width: 784
        }
    }

    fn load_bytes_labels(&self) -> std::io::Result<(Vec<Vec<u8>>, Vec<u8>)> {
        let mut byte_vecs: Vec<Vec<u8>> = vec!();
        let mut labels: Vec<u8> = vec!();
        let iter: ReadDir = fs::read_dir(&self.path)?;
        let entries: Vec<DirEntry> = iter.map(|res| res.unwrap()).collect();
        for entry in entries {
            let dyn_img = image::open(entry.path()).unwrap();
            let mut mono_img = dyn_img.grayscale();
            mono_img.invert();
            let centered = Self::center_digit(&mono_img);
            let byte_slice = centered.as_bytes();
            byte_vecs.push(byte_slice.to_vec());
            //add corresponding label
            let file_s = entry.file_name().into_string().expect("Invalid file test img file name");
            let label = file_s.chars().next()
                .expect("Test img file name empty")
                as u8 - 48;
            labels.push(label);
        }

        return Ok((byte_vecs, labels))
    }

    fn center_digit(img: &DynamicImage) -> DynamicImage {
        //get centroid of image by calculating mean coordinate of turned on pixels
        let mut mean_x: u32 = 0;
        let mut mean_y: u32 = 0;
        let mut x: u32 = 0;
        let mut y: u32 = 0;
        let mut pixels_summed: u32 = 0;
        for v in img.as_luma8().expect("Dynamic img wasn't luma8 image").pixels() {
            if v.0[0] >= 20 { //pixel turned on
                mean_x += x;
                mean_y += y;
                pixels_summed += 1;
            }

            if x == img.width() - 1 { //last of row checked
                x = 0;
                y += 1;
            } else {
                x += 1;
            }
        }
        //now we can compute centroid of digit
        let centroid: (u32, u32) = (mean_x / pixels_summed, mean_y / pixels_summed);
        //println!("Centroid computed: {:?}", centroid);
        //if deviance_x_axis > 0 then digit is too right, if < 0 then digit is too left 
        let deviance_x_axis: i32  = (centroid.0 as i32) - (SIDE as i32 / 2);
        //println!("Deviance_x_axis: {deviance_x_axis}");
        //if deviance_y_axis > 0 then digit is too low, if < 0 then digit is too high 
        let deviance_y_axis: i32  = (centroid.1 as i32) - (SIDE as i32 / 2);
        //println!("Deviance_y_axis: {deviance_y_axis}");
        let too_right_fix: u32 = if deviance_x_axis > 0 { deviance_x_axis as u32} else { 0 };
        let too_left_fix: u32 = if deviance_x_axis < 0 { SIDE as u32 - deviance_x_axis.abs() as u32} else { SIDE as u32 - too_right_fix };
        let too_low_fix: u32 = if deviance_y_axis > 0 { deviance_y_axis as u32} else { 0 };
        let too_high_fix: u32 = if deviance_y_axis < 0 { SIDE as u32 - deviance_y_axis.abs() as u32} else { SIDE as u32 - too_low_fix };
        let cropped = img.crop_imm(too_right_fix, too_low_fix, too_left_fix, too_high_fix);
        let resized = cropped.resize_exact(SIDE as u32, SIDE as u32, imageops::FilterType::CatmullRom);
        resized
    }
    
}