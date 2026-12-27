// Predict: does this compile? If not, which line is rejected, and why?
// Then run, from the course folder:
//   rustc --edition 2024 -o target/drill warmups/broken/01_greeting.rs && target/drill
// Then make it print the expected output, changing as little as you can.
// Expected output: hello hello

fn main() {
    let a = String::from("hello");
    let b = a;
    println!("{a} {b}");
}
