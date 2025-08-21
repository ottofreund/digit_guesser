
use std::{collections::HashMap, u32};

use crate::{constants::{BIT_COUNT, CONSTS}, image_handle::ImageHandle, label_handle::LabelHandle, test_data_handle::TestDataHandle};


pub struct Evaluator {
    pub k: u32 //for k-nearest algorithm
}

impl Evaluator {

    pub fn new(k: u32) -> Self {
        return Evaluator { k:k }
    }

    pub fn evaluate(
        &self, img_handle: &ImageHandle, label_handle: &LabelHandle, test_data_handle: &TestDataHandle, i: usize
    ) -> (u8, u8) {
        let new_img_data: &Vec<u8> = test_data_handle.at_idx(i);
        //k-nearest algorithm
        let mut k_nearest: Vec<(u8, u32)> = vec!(); //tuple._1 = digit, tuple._2 = score || sorted, last: highest diff
        let mut k_th_lowest: u32 = u32::MAX;
        for i in 0..10000 {
            let train_img: &[u8] = img_handle.at_idx(i);
            let mut difference: u32 = 0;
            //iterate each pixel
            for p in 0..BIT_COUNT {
                if difference >= k_th_lowest { //check if can prune
                    break;
                }
                difference += train_img[p].abs_diff(new_img_data[p]) as u32;
            }
            //check if lower than k-th lowest
            if difference < k_th_lowest {
                //check label of training img
                let training_label: u8 = label_handle.at(i);
                if k_nearest.len() >= self.k as usize {
                    k_nearest.pop();
                }
                k_nearest.push((training_label, difference));
                k_nearest.sort_by(|(_, d1), (_, d2)| d1.cmp(d2));
                k_th_lowest = k_nearest.last().unwrap().1;
            }
        }
        //all checked, check most frequent digit in k_nearest
        let mut freq: HashMap<u8, u32> = HashMap::new();
        for (digit, _) in k_nearest {
            *freq.entry(digit).or_insert(0) += 1;
        }
        //check most frequent
        let mut most_freq: (u8, u32) = (10, 0);
        for (digit, freq) in freq.iter() {
            if *freq > most_freq.1 {
                most_freq = (*digit, *freq);
            }
        }
        let correct_label = test_data_handle.label_at(i);
        println!("Guessed {} with majority of {}. Correct was {}", most_freq.0, most_freq.1, correct_label);
        let correct_guess = correct_label == most_freq.0;
        println!("Correct guess: {}", correct_guess);
        return (most_freq.0, correct_label)
    }

}