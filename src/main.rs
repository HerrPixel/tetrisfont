use std::{
    env::{self},
    io::{self, Read},
};

use crate::{
    tetris::{Block, Rotation, get_drop_order_random, get_drop_order_sequential},
    tetris2image::tetris_to_image,
    text2tetris::text_to_tetris,
};
use anyhow::{Result, bail};

mod tetris;
mod tetris2image;
mod text2tetris;

fn main() {
    let (simulate, sequential, input) = parse_args();

    match simulate {
        false => text2tetris(input, sequential),
        true => tetris2image(input),
    }
}

pub fn parse_args() -> (bool, bool, String) {
    let args = env::args();

    let mut simulate = false;
    let mut sequential = false;

    for arg in args {
        if arg == "--simulate" {
            simulate = true;
        }

        if arg == "--sequential" {
            sequential = true;
        }
    }

    let mut input = String::new();
    let _ = io::stdin().read_to_string(&mut input);

    (simulate, sequential, input)
}

pub fn text2tetris(s: String, sequential: bool) {
    let (tetris_chain, starting_blocks) = text_to_tetris(&s);

    let drop_order = match sequential {
        true => get_drop_order_sequential(tetris_chain, starting_blocks),
        false => get_drop_order_random(tetris_chain, starting_blocks, 123456789),
    };

    let instruction_string = drop_order_to_string(drop_order);
    println!("{}", instruction_string);
}

pub fn tetris2image(s: String) {
    let instructions = drop_order_from_string(s).expect("");
    let size_heuristic = instructions
        .iter()
        .map(|(_, _, i)| i + 4)
        .max()
        .unwrap_or(0);
    tetris_to_image(instructions, size_heuristic); // Heuristic, panics if wrong lol
}

pub fn drop_order_to_string(drop_order: Vec<(Block, Rotation, usize)>) -> String {
    let mut s = String::new();

    for (block, rotation, coordinate) in drop_order {
        s.push_str(&format!(
            "{} {} {}\n",
            block.name(),
            rotation.name(),
            coordinate
        ));
    }

    s
}

pub fn drop_order_from_string(input: String) -> Result<Vec<(Block, Rotation, usize)>> {
    let mut drop_order = Vec::new();

    for s in input.lines() {
        let components: Vec<&str> = s.split_whitespace().collect();

        if components.is_empty() {
            continue;
        }

        if components.len() != 3 {
            bail!("Faulty input line {}", s);
        }

        let block = match components[0] {
            "I" => Block::I,
            "L" => Block::L,
            "S" => Block::S,
            "Z" => Block::Z,
            "J" => Block::J,
            "O" => Block::O,
            "T" => Block::T,
            _ => bail!("Faulty input line {}", s),
        };

        let rotation = match components[1] {
            "None" => Rotation::None,
            "Right" => Rotation::Right,
            "Half" => Rotation::Half,
            "Left" => Rotation::Left,
            _ => bail!("Faulty input line {}", s),
        };

        let coordinate: usize = components[2].parse()?;

        drop_order.push((block, rotation, coordinate));
    }

    Ok(drop_order)
}
