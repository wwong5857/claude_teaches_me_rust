// Predict: does this compile? If not, which line is rejected, and why?
// Then run, from the course folder:
//   rustc --edition 2024 -o target/drill warmups/broken/06_index.rs && target/drill
// Then make it print the expected output, changing as little as you can.
// Expected output: a

fn main() {
    let v = vec!["a".to_string(), "b".to_string()];
    let first = v[0];
    println!("{first}");
}
