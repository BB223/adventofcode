use regex::Regex;

pub fn part_one(input: &str) -> Option<String> {
    let (x, y) = find_cooardinates("SHOVEL", input);
    Some(format!("{x},{y}"))
}

fn find_cooardinates(of: &str, input: &str) -> (i32, i32) {
    let clue = find_clue(input, of);
    if let Some(c) = is_at(clue) {
        dbg!("is at", &of, &c);
        return c;
    }
    if let Some(c) = is_from(clue, input) {
        dbg!("is from", &of, &c);
        return c;
    }
    if let Some(c) = is_between(clue, input) {
        dbg!("is between", &of, &c);
        return c;
    }
    panic!()
}

fn is_at(clue: &str) -> Option<(i32, i32)> {
    let re = Regex::new(r"is at (\d+),(\d+)$").unwrap();
    re.captures_iter(clue)
        .map(|c| c.extract())
        .map(|(_, [x, y])| (x.parse::<i32>().unwrap(), y.parse::<i32>().unwrap()))
        .next()
}

fn is_from(clue: &str, input: &str) -> Option<(i32, i32)> {
    let re = Regex::new(r"is ([+-]?\d+),([+-]?\d+) from (.*)$").unwrap();
    let (_, [x, y, base]) = re.captures_iter(clue).map(|c| c.extract()).next()?;
    let (base_x, base_y) = find_cooardinates(base, input);

    let x = x.parse::<i32>().unwrap();
    let y = y.parse::<i32>().unwrap();

    Some((base_x + x, base_y + y))
}

fn is_between(clue: &str, input: &str) -> Option<(i32, i32)> {
    let re = Regex::new(r"is between (.+) and (.+)$").unwrap();
    let (_, [from, to]) = re.captures_iter(clue).map(|c| c.extract()).next()?;

    let (from_x, from_y) = find_cooardinates(from, input);
    let (to_x, to_y) = find_cooardinates(to, input);

    Some(((from_x + to_x) / 2, (from_y + to_y) / 2))
}

fn find_clue<'a>(input: &'a str, clue: &str) -> &'a str {
    let start = String::from(clue) + " ";
    dbg!(&start);
    input.lines().find(|s| s.starts_with(&start)).unwrap()
}

pub fn part_two(input: &str) -> Option<String> {
    let (x, y) = find_cooardinates("X", input);
    Some(format!("{x},{y}"))
}

adventofcode::advent_of_code!(2026, 7, Some(String::from("10185,13797")), None);
