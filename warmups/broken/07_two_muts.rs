// Predict: does this compile? If not, which line is rejected, and why?
// Then run, from the course folder:
//   rustc --edition 2024 -o target/drill warmups/broken/07_two_muts.rs && target/drill
// Then make it print the expected output, changing as little as you can.
// Expected output: [11, 2]

fn main() {
    let mut v = vec![1, 2];
    let a = &mut v;
    a.push(3);
    let b = &mut v;
    b.pop();
    b[0] += 10;
    println!("{v:?}");
}
