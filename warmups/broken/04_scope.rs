// Predict: does this compile? If not, which line is rejected, and why?
// Then run, from the course folder:
//   rustc --edition 2024 -o target/drill warmups/broken/04_scope.rs && target/drill
// Then make it print the expected output, changing as little as you can.
// Expected output: 5

fn main() {
    let r;
    {
        let x = 5;
        r = &x;
    }
    println!("{r}");
}
