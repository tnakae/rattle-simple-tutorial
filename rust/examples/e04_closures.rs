// Chapter 4: closures and iterators

fn apply_twice<F: Fn(u32) -> u32>(f: F, x: u32) -> u32 {
    f(f(x))
}

fn main() {
    // |arguments| body is a closure (a function with no name)
    let double = |n: u32| n * 2;
    println!("double(21) = {}", double(21));
    println!("apply_twice(double, 5) = {}", apply_twice(double, 5));

    // It can capture variables from outside
    let offset = 100;
    let shift = |n: u32| n + offset;
    println!("shift(1) = {}", shift(1));

    // Chaining the methods of an iterator
    let words = ["apple", "kiwi", "banana", "fig"];
    let long: Vec<&str> = words.iter().filter(|w| w.len() > 3).cloned().collect();
    let lengths: Vec<usize> = words.iter().map(|w| w.len()).collect();
    let total: usize = lengths.iter().sum();
    println!("long words = {:?}", long);
    println!("lengths = {:?}, total = {}", lengths, total);
}
