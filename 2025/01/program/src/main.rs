use std::fs::File;
use std::io::{BufReader, prelude::*};

pub fn file_to_vec(filename: String) -> Vec<(char, i32)> {
    let mut sequence: Vec<(char, i32)> = vec![];
    let file = File::open(filename).unwrap();
    let reader = BufReader::new(file);

    for line in reader.lines() {
        let _val = line.ok().unwrap();
        let _dir = _val.chars().nth(0).unwrap();
        let _num = _val[1..].to_string().parse().unwrap();
        sequence.push((_dir, _num));
    }
    sequence
}

pub fn rotator(mut curr: i32, _rota: (char, i32)) -> i32 {
    let _dir = _rota.0;
    println!("value: {:?}", _rota);
    println!("before  match: {curr}");
    match _dir {
        'L' => curr -= _rota.1,
        'R' => curr += _rota.1,
        _ => println!("Invalid Direction"),
    }
    println!("after  match: {curr}");
    curr
}

pub fn min_max(mut curr: i32, min: i32, max: i32) -> i32 {
    if curr > max {
        curr -= max + 1;
        println!("Subracted By Max");
    } else if curr < min {
        curr += max + 1;
        println!("Added By Max");
    }
    curr
}

pub fn pass_extract_p1(sequence: Vec<(char, i32)>) -> i32 {
    let min = 0;
    let max = 99;
    let mut curr = 50;
    let mut count = 0;

    for _rota in sequence {
        curr = rotator(curr, _rota);

        while curr > max || curr < min {
            curr = min_max(curr, min, max);
        }
        if curr == 0 {
            count += 1;
            println!("+1 added, current zeros:{count}");
        }
    }
    count
}

pub fn pass_extract_p2(sequence: Vec<(char, i32)>) -> i32 {
    let min = 0;
    let max = 99;
    let mut curr = 50;
    let mut count = 0;

    for _rota in sequence {
        curr = rotator(curr, _rota);

        while (curr > max || curr < min) & (curr != 0) {
            curr = min_max(curr, min, max);
            count += 1;
            println!("+1 added, current zeros:{count}");
        }
    }
    count
}

fn main() {
    let filename = String::from("input.txt");
    let _seq = file_to_vec(filename);
    //let _ans1 = pass_extract_p1(_seq.clone());
    //println!("password_p1: {_ans1}");
    let _ans2 = pass_extract_p2(_seq);
    println!("password_p2: {_ans2}");
}
