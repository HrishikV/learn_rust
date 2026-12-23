use std::io;

#[derive(Debug, Clone, PartialEq, Copy)]
enum Move {
    Rock,
    Paper,
    Scissors,
}

enum Outcome {
    Win,
    Draw,
    Lose,
}
fn main() {
    let mut win = 0;
    let mut losses = 0;
    let mut draws = 0;
    println!("Your move Rock paper scissors or quit");

    loop {
        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("sucks");
        if input.trim().eq_ignore_ascii_case("quit") {
            break;
        }
        let computer = rand_move();
        let player = match parse_move(&input) {
            Some(m) => m,
            _ => {
                println!("Unkown input");
                continue;
            }
        };
        println!("Computer played {computer:?}");

        match judge(player, computer) {
            Outcome::Win => {
                win += 1;
                println!("You win");
            }
            Outcome::Draw => {
                draws += 1;
                println!("Its a draw");
            }
            Outcome::Lose => {
                losses += 1;
                println!("You lost");
            }
        }
    }
    println!("You won:{win} , You Lost:{losses}, You drew:{draws}");
}

fn rand_move() -> Move {
    match rand::random_range(0..3) {
        0 => Move::Rock,
        1 => Move::Paper,
        _ => Move::Scissors,
    }
}

fn parse_move(text: &str) -> Option<Move> {
    match text.trim().to_lowercase().as_str() {
        "rock" | "r" => Some(Move::Rock),
        "paper" | "p" => Some(Move::Paper),
        "scissors" | "s" => Some(Move::Scissors),
        _ => None,
    }
}

fn judge(player: Move, computer: Move) -> Outcome {
    use Move::{Paper, Rock, Scissors};

    match (player, computer) {
        (Rock, Scissors) | (Scissors, Paper) | (Paper, Rock) => Outcome::Win,
        (a, b) if a == b => Outcome::Draw,
        _ => Outcome::Lose,
    }
}
