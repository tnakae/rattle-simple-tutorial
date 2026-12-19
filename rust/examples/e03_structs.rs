// Chapter 3: structs and methods

#[derive(Debug, Clone, Copy)] // implements printing and copying for us
struct Point {
    x: i32,
    y: i32,
}

impl Point {
    // A function with no `self` (an associated function). Call it as Point::new(1, 2)
    fn new(x: i32, y: i32) -> Point {
        Point { x, y }
    }

    // `&self`: a method that only reads
    fn manhattan(&self) -> i32 {
        self.x.abs() + self.y.abs()
    }

    // `&mut self`: a method that changes the value
    fn shift(&mut self, dx: i32) {
        self.x += dx;
    }
}

#[derive(Debug)]
struct Counter {
    count: u32,
}

impl Counter {
    fn new() -> Counter {
        Counter { count: 0 }
    }
    fn tick(&mut self) {
        self.count += 1;
    }
    fn get(&self) -> u32 {
        self.count
    }
}

fn main() {
    let mut p = Point::new(3, -4);
    println!("distance of {:?} = {}", p, p.manhattan());
    p.shift(2);
    println!("shifted: {:?}", p);

    let mut c = Counter::new();
    c.tick();
    c.tick();
    println!("counter = {} ({:?})", c.get(), c);
}
