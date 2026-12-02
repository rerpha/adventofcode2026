use std::fs;

fn waypoint_to_value(w: char) -> u16 {
    match w {
        'r' => 1,
        'o' => 2,
        'y' => 3,
        'g' => 4,
        'b' => 5,
        'v' => 6,
        _ => 0,
    }
}

pub fn day2() {
    let data: Vec<char> = fs::read("inputs/day2.txt")
        .unwrap()
        .iter()
        .map(|c| char::from_u32(*c as u32).unwrap())
        .collect();

    let mut res = 0;
    let mut last = waypoint_to_value('r');

    for w in data {
        let new = waypoint_to_value(w);
        let distance = (new + 6 - last) % 6;
        res += if distance == 0 { 6 } else { distance };
        last = new;
    }
    println!("{res}");
}
