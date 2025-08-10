use hex_literal::hex;
use md5::{Digest, Md5};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::sync::Mutex;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering::Relaxed;
use std::thread;

fn main() {
    // TODO accept wordlist, hash, and mode from command line
    // TODO statistics: hashes/sec
    let file = File::open("./dictionary_no_match.txt").unwrap();
    let reader = BufReader::new(file);
    let hash: &str = "5eb63bbbe01eeed093cb22bb8f5acdc3";
    let hash_bytes = hex!("5eb63bbbe01eeed093cb22bb8f5acdc3").to_vec();
    let mode = "md5";
    let candidates: Vec<String> = reader.lines().map(|l| l.unwrap()).collect();
    let candidates_mutex = Mutex::new(candidates);
    let no_more_candidates = AtomicBool::new(false);
    let match_found = AtomicBool::new(false);

    thread::scope(|s| {
        // spawn 100 threads
        for _t in 1..=100 {
            s.spawn(|| {
                while !no_more_candidates.load(Relaxed) && !match_found.load(Relaxed) {
                    let candidate = candidates_mutex.lock().unwrap().pop();
                    if candidate.is_none() {
                        no_more_candidates.store(true, Relaxed);
                    } else {
                        let candidate = candidate.unwrap();
                        let mut result: Vec<u8> = vec![];
                        if mode == "md5" {
                            result = md5_hash(&candidate);
                        }
                        if result == hash_bytes {
                            println!("\n{}:{}", hash, &candidate);
                            match_found.store(true, Relaxed);
                        }
                    }
                }
            });
        }
    });

    if no_more_candidates.load(Relaxed) {
        println!("No matches found.");
    }
}

fn md5_hash(candidate: &String) -> Vec<u8> {
    let mut hasher = Md5::new();
    hasher.update(&candidate);
    hasher.finalize().to_vec()
}
