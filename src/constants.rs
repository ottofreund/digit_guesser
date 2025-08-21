use std::env;
use std::path::{Path, PathBuf};
use once_cell::sync::Lazy;

pub struct Constants {
    pub T_IMAGE_PATH: PathBuf,
    pub T_LABEL_PATH: PathBuf,
    pub TEST_FOLDER_PATH: PathBuf
}

impl Constants {
    pub fn default_constants() -> Self {
        let image_path_steps = vec!("assets", "training_data", "10k-images.idx3-ubyte");
        let label_path_steps = vec!("assets", "training_data", "10k-labels.idx1-ubyte");
        let test_folder_steps = vec!("assets", "testing_data");
        return Self::new(&image_path_steps, &label_path_steps, &test_folder_steps);
    }

    pub fn new(image_path_steps: &Vec<&str>, label_path_steps: &Vec<&str>, test_folder_steps: &Vec<&str>) -> Constants {
        return Self {
            T_IMAGE_PATH: PathBuf::from_iter(image_path_steps.iter()),
            T_LABEL_PATH: PathBuf::from_iter(label_path_steps.iter()),
            TEST_FOLDER_PATH: PathBuf::from_iter(test_folder_steps.iter())
        }
    }
}

pub static SIDE: usize = 28;
pub static BIT_COUNT: usize = SIDE * SIDE;
pub static CONSTS: Lazy<Constants> = Lazy::new(|| Constants::default_constants());