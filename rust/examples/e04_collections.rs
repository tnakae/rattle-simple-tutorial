// Chapter 4: Vec, slices and strings

// &[u32] borrows a run of u32s (a slice). A Vec or an array can be passed
fn count_above(readings: &[u32], limit: u32) -> usize {
    let mut count = 0;
    for &x in readings {
        if x > limit {
            count += 1;
        }
    }
    count
}

fn small(items: &[u32], limit: u32) -> Vec<u32> {
    let mut kept = Vec::new();
    for &x in items {
        if x < limit {
            kept.push(x);
        }
    }
    kept
}

fn main() {
    let mut v: Vec<u32> = Vec::new();
    v.push(10);
    v.push(20);
    v.push(30);
    println!("v = {:?}, length {}, first {}", v, v.len(), v[0]);
    let last = v.pop(); // an Option<u32>
    println!("pop -> {:?}, left {:?}", last, v);

    let readings = [3, 9, 1, 12, 7]; // an array of fixed length
    println!("numbers above 5: {}", count_above(&readings, 5));
    println!("only those below 5: {:?}", small(&readings, 5));
    println!("slice of the first 3: {:?}", &readings[0..3]);

    // A String owns its text, and a &str borrows one
    let mut s = String::from("Rat");
    s.push_str("tle");
    let view: &str = &s;
    println!("{view} is {} bytes", view.len());
}
