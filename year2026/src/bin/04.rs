pub fn part_one(input: &str) -> Option<usize> {
    let mut count = 0;
    for line in input.lines() {
        let barcode: Vec<char> = line.chars().collect();

        let mut shortes = usize::MAX;
        'outer: for i in 1..barcode.len() {
            let mut needle = barcode.chunks(i).take(1).next().unwrap().to_vec();
            for code in barcode.chunks(i).skip(1) {
                for id in 0..code.len() {
                    if needle[id] == '?' && code[id] != '?' {
                        needle[id] = code[id];
                    }
                    if code[id] == '?' {
                        continue;
                    }
                    if needle[id] != code[id] {
                        continue 'outer;
                    }
                }
            }
            shortes = i;
            break;
        }

        if shortes == usize::MAX {
            shortes = line.len();
        }

        count += shortes;
    }

    Some(count)
}

pub fn part_two(input: &str) -> Option<usize> {
    let barcode: Vec<char> = input.replace('\n', "").chars().collect();

    let mut shortes = usize::MAX;
    'outer: for i in 1..barcode.len() {
        let mut needle = barcode.chunks(i).take(1).next().unwrap().to_vec();
        for code in barcode.chunks(i).skip(1) {
            for id in 0..code.len() {
                if needle[id] == '?' && code[id] != '?' {
                    needle[id] = code[id];
                }
                if code[id] == '?' {
                    continue;
                }
                if needle[id] != code[id] {
                    continue 'outer;
                }
            }
        }
        shortes = i;
        break;
    }

    if shortes == usize::MAX {
        shortes = barcode.len();
    }

    Some(shortes)
}

adventofcode::advent_of_code!(2026, 4, Some(16), Some(16));
