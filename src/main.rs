use hex_literal::hex;
use md5::{Digest, Md5};
use std::thread;

fn main() {
    let hash = hex!("5eb63bbbe01eeed093cb22bb8f5acdc3");

    thread::scope(|s| {
        s.spawn(|| {
            let candidate = b"hello world";
            let mut hasher = Md5::new();
            hasher.update(candidate);
            let result = hasher.finalize();
            if result == hash.into() {
                println!("Match found: {:?}", str::from_utf8(candidate).unwrap());
            }
        });
    });
}
