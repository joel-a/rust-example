fn main() {
    let x: u8 = 255;
    let y = x + 1; // integer overflow: u8 max is 255
    println!("{}", y);
}