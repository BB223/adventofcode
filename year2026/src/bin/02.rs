pub fn part_one(input: &str) -> Option<i32> {
    let program = input.trim().chars().map(char_index);

    let mut position: i32 = 0;

    for instruction in program {
        let step = (instruction - position).rem_euclid(6);
        let normal_step = if step == 0 { 6 } else { step };

        position += normal_step;
    }

    Some(position)
}

fn char_index(c: char) -> i32 {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("unknown waypoint"),
    }
}
fn char_index2(c: char) -> i32 {
    if c == 'r' {
        return 6;
    }
    char_index(c)
}

pub fn part_two(input: &str) -> Option<i32> {
    let program = input.trim().chars();
    let indx = input.trim().chars().map(char_index);

    let mut program: Vec<_> = program.zip(indx).collect();
    program.sort_unstable_by_key(|a| char_index2(a.0));
    program.reverse();

    let mut position: i32 = 0;

    for (_, instruction) in program {
        let step = (instruction - position).rem_euclid(6);
        let normal_step = if step == 0 { 6 } else { step };

        position += normal_step;
    }

    Some(position)
}

adventofcode::advent_of_code!(2026, 2, Some(11), Some(103));
