use std::io::{self, BufRead};

fn main() {
    let tag = "7589";
    let stdin = io::stdin();
    for line in stdin.lock().lines().map_while(Result::ok) {
        if line.contains("ms=") {
            println!("[{tag}] {line}");
        }
    }
}
