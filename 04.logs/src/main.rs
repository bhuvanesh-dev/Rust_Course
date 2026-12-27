use std::fs;

fn main() {
    let text = fs::read_to_string("logs.txt").expect("Failed to read logs.txt");
    println!("File contents: {:?}", text);
}
