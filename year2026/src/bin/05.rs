use std::collections::HashSet;

use itertools::Itertools;
use rayon::iter::{IntoParallelRefIterator, ParallelBridge, ParallelIterator};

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
            .map(exec_buttons)
            .map(|s| s.parse::<i32>().unwrap())
            .collect::<HashSet<_>>()
            .iter()
            .sum(),
    )
}

fn exec_buttons(buttons: Vec<Button>) -> String {
    let mut display = String::from("0");
    for button in buttons {
        display = exec_button(display, &button);
    }
    display
}

fn exec_button(mut display: String, button: &Button<'_>) -> String {
    match button {
        Button::Number(n) => {
            if display.len() < 4 {
                display.push_str(n);
            }
        }
        Button::Multiply(n) => {
            let display_number: i32 = display.parse().unwrap();
            let s = (display_number * n).to_string();
            if s.len() <= 4 {
                display = s;
            }
        }
        Button::Divide(n) => {
            let display_number: i32 = display.parse().unwrap();
            let s = (display_number / n).to_string();
            if s.len() <= 4 {
                display = s;
            }
        }
        Button::Replace(from, to) => {
            display = display.replace(from, to);
        }
        Button::Oct => {
            let display_number: i32 = display.parse().unwrap();
            let s = format!("{display_number:o}");
            if s.len() <= 4 {
                display = s;
            }
        }
        Button::Backspace => {
            display.pop();
            if display.is_empty() {
                display.push('0');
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

fn re(display: String, buttons: &[Button], mut reachable: Vec<String>) -> Vec<String> {
    for button in buttons {
        let d = exec_button(display.clone(), button);
        if reachable.contains(&d) {
            continue;
        }
        reachable.push(d.clone());
        reachable = re(d, buttons, reachable)
    }
    reachable
}

pub fn part_two(input: &str) -> Option<i32> {
    let buttons = input
        .split_whitespace()
        .map(parse_button)
        .map(Option::unwrap)
        .collect::<Vec<_>>();

    Some(
        re(String::from("0"), &buttons, vec![])
            .par_iter()
            .map(|s| s.parse::<i32>().unwrap())
            .collect::<HashSet<_>>()
            .par_iter()
            .sum(),
    )
}

adventofcode::advent_of_code!(2026, 5, Some(4268), Some(35332647));
