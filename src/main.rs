use crate::{
    tetris::{Block, Rotation, get_drop_order_random, get_drop_order_sequential},
    text2tetris::text_to_tetris,
};

mod tetris;
mod tetris2image;
mod text2tetris;

fn main() {
    let (tetris_chain, starting_blocks) = text_to_tetris("abcdefghijklmnopqrstuvwxyz☆");
    let drop_order = get_drop_order_random(tetris_chain, starting_blocks, 123456789);
    println!("{}", drop_order_string(drop_order));
}

pub fn drop_order_string(drop_order: Vec<(Block, Rotation, usize)>) -> String {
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
