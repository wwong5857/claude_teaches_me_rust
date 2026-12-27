// Predict: does this compile? If not, which line is rejected, and why?
// Then run, from the course folder:
//   rustc --edition 2024 -o target/drill warmups/broken/02_loop.rs && target/drill
// Then make it print the expected output, changing as little as you can.
// Expected output: ann bob, then 2

fn main() {
    let names = vec!["ann".to_string(), "bob".to_string()];
    for name in names {
        print!("{name} ");
    }
    println!("\n{}", names.len());
}
