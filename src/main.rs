use hex_literal::hex;
use md5::{Digest, Md5};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::sync::Mutex;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering::Relaxed;
use std::thread;

fn main() {
    let file = File::open("./dictionary.txt").unwrap();
    let reader = BufReader::new(file);
    let hash: &str = "5eb63bbbe01eeed093cb22bb8f5acdc3";
    let hash_bytes = hex!("5eb63bbbe01eeed093cb22bb8f5acdc3");
    let candidates: Vec<String> = reader.lines().map(|l| l.unwrap()).collect();
    let m_candidates = Mutex::new(candidates);
    // break the loop on success or empty dictionary
    let break_the_loop = AtomicBool::new(false);

    thread::scope(|s| {
        // spawn 100 threads
        for _t in 1..=100 {
            s.spawn(|| {
                dbg!(thread::current());
                while break_the_loop.load(Relaxed) == false {
                    let candidate = m_candidates.lock().unwrap().pop();
                    if candidate.is_none() {
                        println!("No matches found.");
                        break_the_loop.store(true, Relaxed);
                    } else {
                        let candidate = candidate.unwrap();
                        let mut hasher = Md5::new();
                        hasher.update(&candidate);
                        let result = hasher.finalize();
                        if result == hash_bytes.into() {
                            println!("\n{}:{}", hash, &candidate);
                            break_the_loop.store(true, Relaxed);
                        }
                    }
                }
            });
        }
    });
}
