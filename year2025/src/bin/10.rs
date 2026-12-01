use std::{
    collections::{BinaryHeap, HashMap},
    hash::{Hash, Hasher},
};

use indicatif::ParallelProgressIterator;
use itertools::Itertools;
use rayon::{ThreadPoolBuilder, prelude::*};
use regex::Regex;

pub fn part_one(input: &str) -> Option<usize> {
    let lines = input.lines();

    let lights_regex = Regex::new(r"\[[\.#]+\]").unwrap();
    let button_regex = Regex::new(r"\(\d(?:,\d)*\)*").unwrap();

    let solution = lines
        .clone()
        .par_bridge()
        .progress_count(lines.count() as u64)
        .map(|line| {
            let light_requirements: Vec<char> = lights_regex
                .find(line)
                .map(|matches| matches.as_str())
                .map(remove_parentheses)
                .unwrap()
                .chars()
                .collect();

            let buttons: Vec<Button> = button_regex
                .captures_iter(line)
                .map(|captures| captures.get_match().as_str())
                .map(remove_parentheses)
                .map(|button_str| {
                    button_str
                        .chars()
                        .flat_map(|char| char.to_digit(10))
                        .map(|digit| digit as u8)
                        .collect()
                })
                .collect();
            (buttons, light_requirements)
        })
        .map(|(buttons, light_requirements)| brute_force(&buttons, &light_requirements, 0).unwrap())
        .sum();
    Some(solution)
}

type Button = Vec<u8>;

fn remove_parentheses(value: &str) -> &str {
    let mut chars = value.chars();
    chars.next();
    chars.next_back();
    chars.as_str()
}

fn brute_force(buttons: &[Button], light_requirements: &[char], presses: usize) -> Option<usize> {
    if presses == 10 {
        return None;
    }

    if buttons
        .iter()
        .combinations_with_replacement(presses)
        .any(|combination| {
            let mut lights = vec![0; light_requirements.len()];
            for button in combination {
                for &index in button {
                    lights[index as usize] += 1;
                }
            }
            light_requirements.iter().enumerate().all(|(i, c)| {
                if *c == '.' {
                    lights[i] % 2 == 0
                } else {
                    lights[i] % 2 == 1
                }
            })
        })
    {
        return Some(presses);
    }

    brute_force(buttons, light_requirements, presses + 1)
}

pub fn part_two(input: &str) -> Option<i32> {
    // example input
    //
    // [.##.] (3) (1,3) (2) (2,3) (0,2) (0,1) {3,5,4,7}
    // [...#.] (0,2,3,4) (2,3) (0,4) (0,1,2) (1,2,3,4) {7,5,12,7,2}
    // [.###.#] (0,1,2,3,4) (0,3,4) (0,1,2,4,5) (1,2) {10,11,11,5,10,5}
    //
    let pool = ThreadPoolBuilder::new().num_threads(10).build().unwrap();
    let lines = input.lines();

    let joltage_regex = Regex::new(r"\{\d+(?:,\d+)*\}").unwrap();
    let button_regex = Regex::new(r"\(\d(?:,\d)*\)*").unwrap();

    let solution = pool.install(|| {
        lines
            .clone()
            .par_bridge()
            .progress_count(lines.count() as u64)
            .map(|line| {
                let joltage_requirements: Vec<i16> = joltage_regex
                    .find(line)
                    .map(|matches| matches.as_str())
                    .map(remove_parentheses)
                    .unwrap()
                    .split(',')
                    .flat_map(|c| c.parse().ok())
                    .collect();

                let buttons: Vec<Button> = button_regex
                    .captures_iter(line)
                    .map(|captures| captures.get_match().as_str())
                    .map(remove_parentheses)
                    .map(|button_str| {
                        button_str
                            .chars()
                            .flat_map(|char| char.to_digit(10))
                            .map(|digit| digit as u8)
                            .collect()
                    })
                    .collect();
                (buttons, joltage_requirements)
            })
            .map(|(buttons, joltage_requirements)| a_star(&buttons, &joltage_requirements))
            .sum()
    });
    Some(solution)
}

// State for A* algorithm
#[derive(PartialEq, Eq, Hash, Clone, Debug)]
struct State {
    joltages: Vec<i16>,
    cost: i32,
    heuristic: i32,
}

impl Ord for State {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        (self.cost + self.heuristic)
            .cmp(&(other.cost + other.heuristic))
            .reverse()
    }
}

impl PartialOrd for State {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

fn heuristic(joltages: &[i16]) -> i32 {
    // Simple heuristic: sum of all remaining joltage values
    // This is admissible because each button press can reduce at most
    // the number of lights it affects by 1
    joltages.iter().sum::<i16>() as i32
}

// Simple hash function for the state
fn hash_state(joltages: &[i16]) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    // Hash the packed representation to save memory in the hashmap
    joltages.hash(&mut hasher);
    hasher.finish()
}

fn a_star(buttons: &[Button], joltage_requirements: &[i16]) -> i32 {
    let mut heap = BinaryHeap::new();
    let mut explored = HashMap::new();

    // Reusable buffer for calculating next states
    let mut calc_buffer: Vec<i16> = joltage_requirements.to_vec();

    // Early pruning: calculate maximum possible reduction per button
    let max_reductions: Vec<u8> = buttons.iter().map(|button| button.len() as u8).collect();

    let initial_state = State {
        joltages: joltage_requirements.to_vec(),
        cost: 0,
        heuristic: heuristic(joltage_requirements),
    };

    let initial_hash = hash_state(&initial_state.joltages);
    explored.insert(initial_hash, 0);
    heap.push(initial_state);

    while let Some(State { joltages, cost, .. }) = heap.pop() {
        if joltages.iter().all(|c| *c == 0) {
            return cost;
        }

        for (button_idx, button) in buttons.iter().enumerate() {
            // Early pruning: skip buttons that can't possibly help
            let total_joltage: i16 = joltages.iter().sum();
            if total_joltage <= max_reductions[button_idx] as i16 {
                // This button can reduce all remaining joltage in one press
                // Only consider it if we're close to the solution
                if total_joltage > 0 {
                    calc_buffer.copy_from_slice(&joltages);
                    for &index in button {
                        calc_buffer[index as usize] -= 1;
                    }

                    if calc_buffer.iter().all(|&j| j >= 0) {
                        let new_cost = cost + 1;
                        let next_hash = hash_state(&calc_buffer);

                        if explored
                            .get(&next_hash)
                            .is_none_or(|&existing_cost| new_cost < existing_cost)
                        {
                            let h = heuristic(&calc_buffer);
                            explored.insert(next_hash, new_cost);
                            heap.push(State {
                                joltages: calc_buffer.clone(),
                                cost: new_cost,
                                heuristic: h,
                            });
                        }
                    }
                }
                continue;
            }

            // Calculate next state in reusable buffer
            calc_buffer.copy_from_slice(&joltages);
            for &index in button {
                calc_buffer[index as usize] -= 1;
            }

            // Early pruning: skip invalid states immediately
            if calc_buffer.iter().any(|&j| j < 0) {
                continue;
            }

            let new_cost = cost + 1;
            let next_hash = hash_state(&calc_buffer);

            // Only process if this is a better path
            if explored
                .get(&next_hash)
                .is_none_or(|&existing_cost| new_cost < existing_cost)
            {
                let h = heuristic(&calc_buffer);
                explored.insert(next_hash, new_cost);

                heap.push(State {
                    joltages: calc_buffer.clone(),
                    cost: new_cost,
                    heuristic: h,
                });
            }
        }
    }

    unreachable!()
}

adventofcode::advent_of_code!(2025, 10, Some(7), Some(33));
