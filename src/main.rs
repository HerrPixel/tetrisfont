use crate::{
    tetris::{get_drop_order, show_drop_order},
    text2tetris::text_to_tetris,
};

mod tetris;
mod tetris2image;
mod text2tetris;

fn main() {
    let (tetris_chain, starting_blocks) = text_to_tetris("abcdefghijklmnopqrstuvwxyz☆");
    let drop_order = get_drop_order(tetris_chain, starting_blocks, 123456789);
    println!("{}", show_drop_order(drop_order));
}
