// Predict: does this compile? If not, which line is rejected, and why?
// Then run, from the course folder:
//   rustc --edition 2024 -o target/drill warmups/broken/05_return.rs && target/drill
// Then make it print the expected output, changing as little as you can.
// Expected output: hi

fn make() -> &str {
    let s = String::from("hi");
    &s
}

fn main() {
    println!("{}", make());
}
