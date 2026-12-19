// Chapter 3: ownership and borrowing

fn total_length(words: &Vec<String>) -> usize {
    // Borrowed with `&`, so it only reads. The caller keeps ownership
    let mut total = 0;
    for w in words {
        total += w.len();
    }
    total
}

fn shout(words: &mut Vec<String>) {
    // Borrowed with `&mut`, so it may change it
    words.push(String::from("!"));
}

fn consume(words: Vec<String>) -> usize {
    // Taken by value (moved), so this function becomes the owner
    words.len()
} // `words` is dropped here

fn main() {
    // A `Copy` type such as an integer is copied when assigned
    let a = 5;
    let b = a;
    println!("a = {a}, b = {b}");

    // A String or a Vec is moved when assigned, and the old variable can't be used
    let s1 = String::from("hello");
    let s2 = s1; // ownership moves to s2 here
    // println!("{s1}");  // <- compile error: s1 can't be used any more
    let s3 = s2.clone(); // `clone` makes a copy
    println!("s2 = {s2}, s3 = {s3}");

    let mut words = vec![String::from("rattle"), String::from("antt")];
    println!("total length = {}", total_length(&words)); // a shared borrow
    shout(&mut words); // a mutable borrow
    println!("words = {:?}", words);
    let n = consume(words); // a move
    // println!("{:?}", words); // <- compile error: words has been moved
    println!("count = {n}");
}
