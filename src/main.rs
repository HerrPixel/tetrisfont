use crate::{
    tetris::{Block, Rotation, get_drop_order_random, get_drop_order_sequential},
    tetris2image::tetris2image,
    text2tetris::text_to_tetris,
};
use anyhow::{Result, bail};

mod tetris;
mod tetris2image;
mod text2tetris;

fn main() {
    let (tetris_chain, starting_blocks) = text_to_tetris("abcdefghijklmnopqrstuvwxyz☆");
    let drop_order = get_drop_order_random(tetris_chain, starting_blocks, 123456789);

    let instruction_string = drop_order_to_string(drop_order);
    println!("{}", instruction_string);

    let instructions = drop_order_from_string(instruction_string).unwrap();
    tetris2image(instructions, 27);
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
