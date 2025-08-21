use core::num;
use std::collections::VecDeque;
use std::fs::*;
use std::path::{Path, PathBuf};
use crate::image_handle::ImageHandle;
use crate::label_handle::LabelHandle;

pub struct MNISTReader {
    pub img_path: PathBuf,
    pub label_path: PathBuf,
    pub expected_img_data_type: u8,
    pub expected_label_data_type: u8
}

impl MNISTReader {
    pub fn new(
        rel_img_path: &PathBuf, 
        rel_label_path: &PathBuf, 
        expected_img_data_type: u8, 
        expected_label_data_type: u8
    ) -> Self {
        let rel_img_copy: PathBuf = rel_img_path.clone();
        let rel_label_copy: PathBuf = rel_label_path.clone();
        //get user unique start path
        let mut whole_img_path: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let mut whole_label_path: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        //add relative constant path to unique start path
        whole_img_path.push(rel_img_copy);
        whole_label_path.push(rel_label_copy);
        return Self { img_path: whole_img_path, label_path: whole_label_path, expected_img_data_type: expected_img_data_type, expected_label_data_type: expected_label_data_type }
    }

    pub fn get_image_handle(&self) -> ImageHandle {
        let mut byte_vec: Vec<u8> = self.to_byte_vec(&self.img_path, self.expected_img_data_type);
        //drop first 16 bits so that only data remains
        return ImageHandle {
            byte_vec: byte_vec,
            start_byte: 16
        }
    }

    pub fn get_label_handle(&self) -> LabelHandle {
        let mut byte_vec: Vec<u8> = self.to_byte_vec(&self.label_path, self.expected_label_data_type);
        //drop first 8 bits so that only data remains
        return LabelHandle {
            byte_vec: byte_vec,
            start_byte: 8
        }
    }

    //converts file to byte vec and checks that data type is expected
    fn to_byte_vec(&self, path: &PathBuf, expected_data_type: u8) -> Vec<u8> {
        //read into byte vector
        let read_res: Result<Vec<u8>, std::io::Error> = read(path);
        let byte_vec: Vec<u8> = match read_res {
            Ok(vec) => vec,
            Err(error) => {
                eprintln!("Got error: {}", error);
                panic!("Failed reading file");
            }
        };
        println!("File found!");
        let data_type = byte_vec[2];
        //println!("Data type: {}", data_type);
        if data_type != expected_data_type {
            panic!("Data type of file wasn't {}, instead found {}", expected_data_type, byte_vec[2]);
        }

        let num_of_dimensions = byte_vec[3];
        //println!("Num of dimensions: {}", num_of_dimensions);
        
        return byte_vec;
    }
}