use std::collections::HashMap;
use std::time::SystemTime;

use show_image::{event::*, WindowProxy};
use show_image::{create_window, ImageInfo, ImageView};

use crate::constants::*;
use crate::label_handle::LabelHandle;
use crate::test_data_handle::TestDataHandle;
use crate::mnist_reader::MNISTReader;
use crate::constants::CONSTS;
use crate::image_handle::ImageHandle;
use crate::test_loader::TestLoader;
use crate::showable::Showable;
use crate::evaluator::Evaluator;

mod constants;
mod mnist_reader;
mod image_handle;
mod label_handle;
mod test_loader;
mod test_data_handle;
mod showable;
mod evaluator;

#[show_image::main]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let reader: MNISTReader = MNISTReader::new(&CONSTS.T_IMAGE_PATH, &CONSTS.T_LABEL_PATH, 8, 8);
    let img_handle = reader.get_image_handle();
    let label_handle = reader.get_label_handle();
    let test_loader = TestLoader::new(&CONSTS.TEST_FOLDER_PATH);
    let test_data_handle = test_loader.get_test_data_handle();
    
    

    //run_image_shower(&test_data_handle, "Test").unwrap();
    //run_image_shower(&img_handle, "Train").unwrap();
    run_evaluator(&test_data_handle, &img_handle, &label_handle);

    Ok(())
}

fn run_image_shower<T: Showable>(showable_obj: &T, title: &str) -> Result<(), Box<dyn std::error::Error>> {
    let window = create_window(title, Default::default()).unwrap();

    show_img_at(showable_obj, &window, 0);

    for event in window.event_channel()? {
        
        if let WindowEvent::CloseRequested { .. } = event {
            println!("requested exit");
            break;
        }
    }

    Ok(())
}

fn run_evaluator(test_data_handle: &TestDataHandle, img_handle: &ImageHandle, label_handle: &LabelHandle) -> () {
    let k: u32 = 3;
    let evaluator = Evaluator::new(k);
    let mut correct = 0;
    let mut wrong = 0;

    let mut wrong_freq: HashMap<u8, Vec<u8>> = HashMap::new(); 

    let now = SystemTime::now();

    for i in 0..test_data_handle.byte_vecs.len() {
        let res: (u8, u8) = evaluator.evaluate(img_handle, label_handle, test_data_handle, i);
        let correct_guess = res.0 == res.1;
        if correct_guess {
            correct += 1;
        } else {
            wrong += 1;
            wrong_freq.entry(res.1).and_modify(|v| v.push(res.0)).or_insert(vec!(res.0));
        }
    }
    println!("Correct: {correct}");
    println!("Wrong: {wrong}");
    println!("Elapsed {}s", now.elapsed().unwrap().as_secs());
    println!("Incorrect guesses for each digit: {:#?}", wrong_freq);
}
    
fn show_img_at<T: Showable>(showable_obj: &T, window: &WindowProxy, i: usize) -> () {
        let img_buff: image::ImageBuffer<image::Luma<u8>, Vec<u8>> = showable_obj.to_img_buff(i);
        let img_view = ImageView::new(ImageInfo::mono8(28, 28), &img_buff);
        window.set_image("image!", img_view).unwrap();
    }