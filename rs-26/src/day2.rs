use std::collections::HashMap;
use std::fs;

pub fn main() {
    let input = fs::read_to_string("02.txt").unwrap();

    let mut pos_p1 = 0;
    for c in input.trim().chars() {
        let x = charindex(c);
        if x <= pos_p1 % 6 {
            pos_p1 += 6 - pos_p1 % 6 + x;
        } else {
            pos_p1 += x - pos_p1 % 6;
        }
    }

    let mut map = HashMap::new();
    for c in input.trim().chars() {
        *map.entry(c).or_insert(0) += 1u32;
    }

    let mut pos_p2 = 0;
    let mut last = 'r';
    for c in "rvbgyo".chars() {
        if let Some(n) = map.get(&c) {
            pos_p2 += n * 6;
            last = c;
        }
    }
    pos_p2 -= 6 - charindex(last);

    println!("{} {}", pos_p1, pos_p2);
}

fn charindex(c: char) -> u32 {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!(),
    }
}
