struct Input<'a> {
    seed: &'a str,
    start: usize,
    length: usize,
}

fn parse_input(input: &str) -> Input<'_> {
    let mut lines = input.lines();
    let seed = lines.next().unwrap().split(':').next_back().unwrap().trim();
    let start = lines
        .next()
        .unwrap()
        .split(':')
        .next_back()
        .unwrap()
        .trim()
        .parse()
        .unwrap();
    let length = lines
        .next()
        .unwrap()
        .split(':')
        .next_back()
        .unwrap()
        .trim()
        .parse()
        .unwrap();
    Input {
        seed,
        start,
        length,
    }
}

fn extend_pass(input: &Input) -> String {
    let mut out = String::from(input.seed);
    let mut i = 0;
    while out.len() < input.start + input.length {
        let slice = &out[i..i + i + 1];
        out.push_str(&slice.chars().rev().collect::<String>());

        i += 1;
    }
    out
}
pub fn part_one(input: &str) -> Option<String> {
    let inp = parse_input(input);
    let pass_string = extend_pass(&inp);
    let pass = String::from(&pass_string[inp.start - 1..inp.start - 1 + inp.length]);
    Some(pass)
}

pub fn part_two(input: &str) -> Option<String> {
    let inp = parse_input(input);
    let new_inp = Input {
        start: inp.start + 100000000000000,
        ..inp
    };
    let pass_string = extend_pass(&new_inp);
    let pass = String::from(&pass_string[inp.start - 1..inp.start - 1 + inp.length]);
    Some(pass)
}

adventofcode::advent_of_code!(
    2026,
    8,
    Some(String::from("dceacbed")),
    Some(String::from("edebcaac"))
);
