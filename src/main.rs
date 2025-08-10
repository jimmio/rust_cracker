use hex_literal::hex;
use md5::{Digest, Md5};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::sync::Mutex;
use std::thread;

fn main() {
    let file = File::open("./dictionary.txt").unwrap();
    let reader = BufReader::new(file);
    let hash = hex!("5eb63bbbe01eeed093cb22bb8f5acdc3");
    let candidates: Vec<String> = reader.lines().map(|l| l.unwrap()).collect();
    let m_candidates = Mutex::new(candidates);

    thread::scope(|s| {
        loop {
            s.spawn(|| {
                let mut hasher = Md5::new();
                let candidate = m_candidates.lock().unwrap().pop().unwrap();
                let candidate_clone = candidate.clone();
                drop(candidate);
                hasher.update(&candidate_clone);
                let result = hasher.finalize();
                if result == hash.into() {
                    println!("Match found: {:?}", &candidate_clone);
                }
            });
        }
    });
}
