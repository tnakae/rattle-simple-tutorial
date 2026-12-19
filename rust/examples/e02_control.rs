// Chapter 2: functions and control flow

// fn name(argument: type, ...) -> result type { body }
fn add(a: u32, b: u32) -> u32 {
    a + b // the last expression, with no semicolon, is the result
}

// `if` is an expression, with a value
fn larger(x: u8, y: u8) -> u8 {
    if x < y { y } else { x }
}

// `return` leaves early
fn first_even(limit: u32) -> u32 {
    let mut n = 1;
    while n <= limit {
        if n % 2 == 0 {
            return n;
        }
        n += 1;
    }
    0
}

fn main() {
    println!("add(2, 3) = {}", add(2, 3));
    println!("larger(7, 4) = {}", larger(7, 4));
    println!("first_even(9) = {}", first_even(9));

    // `for` walks through a range or a collection. 0..5 is 0, 1, 2, 3, 4
    let mut sum = 0;
    for i in 0..5 {
        sum += i;
    }
    println!("sum of 0 to 4 = {sum}");

    // `loop` runs until a `break`. A value after `break` becomes the value of the loop
    let mut x = 1;
    let power = loop {
        x *= 2;
        if x > 100 {
            break x;
        }
    };
    println!("first power of 2 above 100 = {power}");
}
