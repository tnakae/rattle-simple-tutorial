// Chapter 4: traits and generics

// A trait: a promise that a type has these operations
trait Score {
    fn score(&self) -> u8;
}

struct Tally {
    count: u8,
}

impl Score for Tally {
    fn score(&self) -> u8 {
        self.count
    }
}

struct Pair<T> {
    left: T,
    right: T,
}

// `T: Score` is a bound: only types that implement Score
impl<T: Score> Score for Pair<T> {
    fn score(&self) -> u8 {
        best(&self.left, &self.right)
    }
}

fn max(x: u8, y: u8) -> u8 {
    if x < y { y } else { x }
}

// A generic function: it works for any type that implements Score
fn best<T: Score>(x: &T, y: &T) -> u8 {
    max(x.score(), y.score())
}

fn main() {
    let a = Tally { count: 7 };
    let b = Tally { count: 41 };
    println!("best = {}", best(&a, &b));

    let pair = Pair { left: Pair { left: Tally { count: 7 }, right: Tally { count: 41 } },
                      right: Pair { left: Tally { count: 9 }, right: Tally { count: 2 } } };
    println!("score of the nested Pair = {}", pair.score());
}
