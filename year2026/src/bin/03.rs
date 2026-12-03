struct Forest {
    flora: Vec<Flora>,
    size: usize,
}

impl Forest {
    fn new(input: &str) -> Self {
        let lines = input.lines();
        let size = lines.clone().count();
        let flora = lines
            .into_iter()
            .flat_map(|l| {
                l.chars()
                    .map(|c| if c == '#' { Flora::Tree } else { Flora::Ground })
            })
            .collect();
        Self { flora, size }
    }
}
enum Flora {
    Tree,
    Ground,
}

fn count_square(forest: &Forest, top_left: usize) -> i32 {
    let steps = forest.size - top_left.rem_euclid(forest.size);
    let mut squares = 0;
    for top_right in top_left + 1..top_left + steps {
        if matches!(forest.flora[top_right], Flora::Tree) && is_square(forest, top_left, top_right)
        {
            squares += 1
        }
    }
    squares
}

fn count_square2(forest: &Forest, top_left: usize) -> u32 {
    let steps = forest.size - top_left.rem_euclid(forest.size);
    let mut squares = 0;
    for top_right in top_left + 1..top_left + steps {
        let rotations = top_right - top_left;
        for offset in 0..rotations {
            let top_left_tree = forest
                .flora
                .get(top_left + offset)
                .is_some_and(|f| matches!(f, Flora::Tree));
            let top_right_tree = forest
                .flora
                .get(top_right + offset * forest.size)
                .is_some_and(|f| matches!(f, Flora::Tree));
            let bottom_right_tree = forest
                .flora
                .get(top_right + rotations * forest.size - offset)
                .is_some_and(|f| matches!(f, Flora::Tree));
            let bottom_left_tree = forest
                .flora
                .get(top_left + (rotations - offset) * forest.size)
                .is_some_and(|f| matches!(f, Flora::Tree));
            if top_left_tree && top_right_tree && bottom_right_tree && bottom_left_tree {
                squares += 1;
            }
        }
    }
    squares
}

fn is_square(forest: &Forest, top_left: usize, top_right: usize) -> bool {
    let distance = top_right - top_left;
    let bottom_left = forest.size * distance + top_left;
    let bottom_right = forest.size * distance + top_right;

    let is_bottom_left_tree = forest
        .flora
        .get(bottom_left)
        .is_some_and(|f| matches!(f, Flora::Tree));
    let is_bottom_right_tree = forest
        .flora
        .get(bottom_right)
        .is_some_and(|f| matches!(f, Flora::Tree));

    is_bottom_right_tree && is_bottom_left_tree
}
pub fn part_one(input: &str) -> Option<i32> {
    let forest = Forest::new(input);
    let mut squares = 0;
    for (idx, flora) in forest.flora.iter().enumerate() {
        if matches!(flora, Flora::Tree) {
            squares += count_square(&forest, idx);
        }
    }
    Some(squares)
}

pub fn part_two(input: &str) -> Option<u32> {
    let forest = Forest::new(input);
    let mut squares = 0;
    for (idx, _) in forest.flora.iter().enumerate() {
        squares += count_square2(&forest, idx);
    }
    Some(squares)
}

adventofcode::advent_of_code!(2026, 3, Some(30), Some(196));
