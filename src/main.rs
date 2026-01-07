use std::io;

use rand::{distributions::WeightedIndex, prelude::Distribution, Rng};
mod utils;
use utils::*;

const Moves: [&str; 15] = ["+1", "+2", "+3", "*2", "*3", "^2", "^3", "-1", "/2", "/3", "sqrt", "log", "NoP", "", ""];



fn main() {
    

    let mut init_num = rand::thread_rng().gen_range(2..200);




    println!("Your initial number is: {}", init_num);

    loop {
        for _ in 0..2 {
            let index = [7.0, 7.0, 5.0, 5.0, 3.0, 1.0, 0.3];
            let choices = gen_options(&index);
            println!("Choose from one of the three options: ");
            for i in 0..3 {
                println!("{}. {}", i+1, Moves[choices[i]]);
            }
            let move_index = select_move(&choices);
            init_num = apply_move(init_num, move_index);
        }

        let index = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 10.0, 5.0, 3.0, 2.0, 1.0];
        let move_index = gen_one(&index);
        println!("This is the Attack move: {}", Moves[move_index]);
        init_num = apply_move(init_num, move_index);

    }

}

fn gen_options(index: &[f64]) -> [usize ; 3] {
    let mut dist = WeightedIndex::new(index).unwrap();
    let mut choices = [0,0,0];
    for i in 0..3 {
        let choice = dist.sample(&mut rand::thread_rng());
        choices[i] = choice;
        dist.update_weights(&[(choice, &0.0)]).unwrap();
    }
    choices
}

fn gen_one(index: &[f64]) -> usize {
    let dist = WeightedIndex::new(index).unwrap();
    dist.sample(&mut rand::thread_rng())
}

fn select_move(choices: &[usize ; 3]) -> usize {
    let mut result = 0;
    
    loop {
        let mut input = String::new();
        io::stdin()
        .read_line(&mut input)
        .expect("读取输入失败");

        let number: usize = input.trim().parse().unwrap();

        if 1<= number &&number <= 3 {
            result = choices[number-1];
            break;
        } else {
            continue;
        }

    }
    
    result 
}

fn apply_move(mut init_num: u64, move_index: usize) -> u64 {
    match move_index {
        0 => {init_num += 1;}
        1 => {init_num += 2;}
        2 => {init_num += 3;}
        3 => {init_num *= 2;}
        4 => {init_num *= 3;}
        5 => {init_num = init_num * init_num; }
        6 => {init_num = init_num * init_num * init_num; }
        7 => {init_num -= 1; }
        8 => {init_num /= 2;}
        9 => {init_num /= 3; }
        10 => {init_num = sqrt(init_num) }
        11 => {init_num = log2(init_num) }
        12 => {init_num = num_of_prime(init_num);}
        _ => {println!("Invalid choice!");}
    }
    
    println!("Your new number is: {}", init_num);

    init_num
}














