// Chapter 3: enums, match, Option and Result

#[derive(Debug)]
enum Shape {
    Circle(u32),    // radius
    Rect(u32, u32), // width and height
}

fn area3(shape: &Shape) -> u32 {
    // A match that leaves out a case doesn't compile
    match shape {
        Shape::Circle(r) => 3 * r * r,
        Shape::Rect(w, h) => w * h,
    }
}

// Option<T>: a value that is there (Some) or not (None)
fn find(items: &[u32], key: u32) -> Option<usize> {
    let mut i = 0;
    while i < items.len() {
        if items[i] == key {
            return Some(i);
        }
        i += 1;
    }
    None
}

// Result<T, E>: success (Ok) or failure (Err)
fn divide(a: u32, b: u32) -> Result<u32, String> {
    if b == 0 {
        Err(String::from("can't divide by 0"))
    } else {
        Ok(a / b)
    }
}

// `?` returns an Err at once, and takes the value out of an Ok
fn divide_twice(a: u32, b: u32) -> Result<u32, String> {
    let once = divide(a, b)?;
    let twice = divide(once, b)?;
    Ok(twice)
}

fn main() {
    for s in [Shape::Circle(2), Shape::Rect(3, 4)] {
        println!("area of {:?} is about {}", s, area3(&s));
    }

    let items = [5, 8, 13];
    match find(&items, 8) {
        Some(i) => println!("8 is at index {i}"),
        None => println!("8 isn't there"),
    }
    if let Some(i) = find(&items, 21) {
        println!("21 is at index {i}");
    } else {
        println!("21 isn't there");
    }

    println!("{:?}", divide_twice(100, 5));
    println!("{:?}", divide_twice(100, 0));
}
