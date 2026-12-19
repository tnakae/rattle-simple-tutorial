// Chapter 2: values, variables and types
fn main() {
    // `let` makes a variable. Its type is inferred
    let apples = 3;
    let price: u32 = 120; // or written out
    println!("{} apples cost {} yen", apples, apples * price);

    // A variable can't change unless it is marked `mut`
    let mut count = 0;
    count += 1;
    count += 1;
    println!("count = {count}");

    // The main types
    let small: u8 = 255; // an unsigned integer from 0 to 255
    let big: u64 = 10_000_000_000; // `_` only makes it easier to read
    let index: usize = 2; // for indices and lengths
    let signed: i32 = -42; // a signed integer
    let ratio: f64 = 0.5; // a floating-point number
    let ok: bool = true;
    let letter: char = 'A';
    let name: &str = "Rattle"; // a string slice
    println!("{small} {big} {index} {signed} {ratio} {ok} {letter} {name}");

    // Conversions are written out with `as`
    let total = small as u32 + 1; // 256 doesn't fit in a u8
    println!("total = {total}");

    // A new variable with the same name (shadowing)
    let text = "42";
    let text: u32 = text.parse().unwrap();
    println!("text + 1 = {}", text + 1);
}
