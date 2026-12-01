use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};

pub fn day1() {
    let data: Vec<u16> = BufReader::new(File::open("inputs/day1.txt").unwrap())
        .lines()
        .map(|v| v.unwrap().parse().unwrap())
        .collect();

    // Create hashmap to count entries
    let hm: HashMap<u16, u16> = data.into_iter().fold(HashMap::new(), |mut hm, id| {
        *hm.entry(id).or_insert(0) += 1;
        hm
    });

    let mut entries: Vec<_> = hm.iter().collect();
    // sort by value
    entries.sort_by(|a, b| b.1.cmp(a.1));
    // get first 3 and multiply. note the u32 cast here as multiplication overflows otherwise.
    let res: u32 = entries
        .clone()
        .into_iter()
        .take(3)
        .map(|(id, _)| *id as u32)
        .product();
    println!("{res:?}");

    // part 2
    let res2: u32 = entries
        .into_iter()
        .rev()
        .take(3)
        .map(|(id, _)| *id as u32)
        .product();
    println!("{res2:?}");
}
