use std::collections::HashSet;

use itertools::Itertools;
use rayon::iter::{ParallelBridge, ParallelIterator};

pub fn part_one(input: &str) -> Option<i32> {
    let buttons = input
        .split_whitespace()
        .map(parse_button)
        .map(Option::unwrap)
        .collect::<Vec<_>>();

    Some(
        (0..3)
            .map(|_| buttons.iter().cloned())
            .multi_cartesian_product()
            .par_bridge()
            .map(exec_button)
            .map(|s| s.parse::<i32>().unwrap())
            .collect::<HashSet<_>>()
            .iter()
            .sum(),
    )
}

fn exec_button(buttons: Vec<Button>) -> String {
    let mut display = String::from("0");
    for button in buttons {
        match button {
            Button::Number(n) => display.push_str(n),
            Button::Multiply(n) => {
                let display_number: i32 = display.parse().unwrap();
                display = (display_number * n).to_string();
            }
            Button::Divide(n) => {
                let display_number: i32 = display.parse().unwrap();
                display = (display_number / n).to_string();
            }
            Button::Replace(from, to) => {
                display = display.replace(from, to);
            }
            Button::Oct => {
                let display_number: i32 = display.parse().unwrap();
                display = format!("{display_number:o}")
            }
            Button::Backspace => {
                display.pop();
                if display.is_empty() {
                    display.push('0');
                }
            }
        }
    }
    display
}

fn parse_button(button: &str) -> Option<Button<'_>> {
    let body = button.strip_prefix('[')?.strip_suffix(']')?;

    if let Some(n) = body.strip_prefix('*') {
        return Some(Button::Multiply(n.parse().ok()?));
    }
    if let Some(n) = body.strip_prefix('/') {
        return Some(Button::Divide(n.parse().ok()?));
    }
    if let Some((from, to)) = body.split_once("->") {
        return Some(Button::Replace(from, to));
    }
    if body.parse::<i32>().is_ok() {
        return Some(Button::Number(body));
    }

    match body {
        "oct" => Some(Button::Oct),
        "bksp" => Some(Button::Backspace),
        _ => None,
    }
}

#[derive(Clone, Debug)]
enum Button<'a> {
    Number(&'a str),
    Multiply(i32),
    Divide(i32),
    Replace(&'a str, &'a str),
    Oct,
    Backspace,
}

pub fn part_two(_input: &str) -> Option<usize> {
    None
}

adventofcode::advent_of_code!(2026, 5, Some(4268), None);
