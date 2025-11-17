use crate::tetris::Block;
use crate::tetris::DroppedBlock;
use crate::tetris::Rotation;

pub fn text_to_tetris(text: &str) -> (Vec<DroppedBlock>, Vec<usize>) {
    let mut dropped_blocks = Vec::new();
    let mut starting_blocks = Vec::new();
    let mut next_index = 0;

    for (i, char) in text.to_lowercase().chars().enumerate() {
        let char_blocks = char_to_tetris(char, 9 * i, next_index);
        if !char_blocks.is_empty() {
            starting_blocks.push(next_index);
        }
        next_index += char_blocks.len();
        dropped_blocks.extend(char_blocks);
    }
    (dropped_blocks, starting_blocks)
}

pub fn char_to_tetris(char: char, shift: usize, next_index: usize) -> Vec<DroppedBlock> {
    match char {
        'a' => a(shift, next_index),
        'b' => b(shift, next_index),
        'c' => c(shift, next_index),
        'd' => d(shift, next_index),
        'e' => e(shift, next_index),
        'f' => f(shift, next_index),
        'g' => g(shift, next_index),
        'h' => h(shift, next_index),
        'i' => i(shift, next_index),
        'j' => j(shift, next_index),
        'k' => k(shift, next_index),
        'l' => l(shift, next_index),
        'm' => m(shift, next_index),
        'n' => n(shift, next_index),
        'o' => o(shift, next_index),
        'p' => p(shift, next_index),
        'q' => q(shift, next_index),
        'r' => r(shift, next_index),
        's' => s(shift, next_index),
        't' => t(shift, next_index),
        'u' => u(shift, next_index),
        'v' => v(shift, next_index),
        'w' => w(shift, next_index),
        'x' => x(shift, next_index),
        'y' => y(shift, next_index),
        'z' => z(shift, next_index),
        '☆' => star(shift, next_index),
        _ => Vec::new(),
    }
}

pub fn a(shift: usize, next_index: usize) -> Vec<DroppedBlock> {
    vec![
        DroppedBlock {
            block: Block::L,
            rotation: Rotation::None,
            coordinate: shift,
            successor: Some(next_index + 1),
        },
        DroppedBlock {
            block: Block::L,
            rotation: Rotation::Right,
            coordinate: shift + 1,
            successor: Some(next_index + 2),
        },
        DroppedBlock {
            block: Block::J,
            rotation: Rotation::None,
            coordinate: shift + 6,
            successor: Some(next_index + 3),
        },
        DroppedBlock {
            block: Block::O,
            rotation: Rotation::None,
            coordinate: shift,
            successor: Some(next_index + 4),
        },
        DroppedBlock {
            block: Block::J,
            rotation: Rotation::Left,
            coordinate: shift + 4,
            successor: Some(next_index + 5),
        },
        DroppedBlock {
            block: Block::S,
            rotation: Rotation::None,
            coordinate: shift,
            successor: Some(next_index + 6),
        },
        DroppedBlock {
            block: Block::O,
            rotation: Rotation::None,
            coordinate: shift + 6,
            successor: Some(next_index + 7),
        },
        DroppedBlock {
            block: Block::Z,
            rotation: Rotation::None,
            coordinate: shift + 5,
            successor: Some(next_index + 8),
        },
        DroppedBlock {
            block: Block::I,
            rotation: Rotation::Right,
            coordinate: shift + 2,
            successor: None,
        },
    ]
}

pub fn b(shift: usize, next_index: usize) -> Vec<DroppedBlock> {
    vec![
        DroppedBlock {
            block: Block::I,
            rotation: Rotation::Left,
            coordinate: shift,
            successor: Some(next_index + 1),
        },
        DroppedBlock {
            block: Block::I,
            rotation: Rotation::Right,
            coordinate: shift + 2,
            successor: Some(next_index + 2),
        },
        DroppedBlock {
            block: Block::T,
            rotation: Rotation::Right,
            coordinate: shift + 5,
            successor: Some(next_index + 3),
        },
        DroppedBlock {
            block: Block::I,
            rotation: Rotation::Left,
            coordinate: shift + 2,
            successor: Some(next_index + 4),
        },
        DroppedBlock {
            block: Block::I,
            rotation: Rotation::Left,
            coordinate: shift + 2,
            successor: Some(next_index + 5),
        },
        DroppedBlock {
            block: Block::T,
            rotation: Rotation::Right,
            coordinate: shift + 5,
            successor: Some(next_index + 6),
        },
        DroppedBlock {
            block: Block::I,
            rotation: Rotation::Right,
            coordinate: shift + 2,
            successor: Some(next_index + 7),
        },
        DroppedBlock {
            block: Block::O,
            rotation: Rotation::None,
            coordinate: shift,
            successor: Some(next_index + 8),
        },
        DroppedBlock {
            block: Block::L,
            rotation: Rotation::None,
            coordinate: shift,
            successor: Some(next_index + 9),
        },
        DroppedBlock {
            block: Block::L,
            rotation: Rotation::Half,
            coordinate: shift,
            successor: Some(next_index + 10),
        },
        DroppedBlock {
            block: Block::I,
            rotation: Rotation::Right,
            coordinate: shift,
            successor: None,
        },
    ]
}

pub fn c(shift: usize, next_index: usize) -> Vec<DroppedBlock> {
    vec![
        DroppedBlock {
            block: Block::I,
            rotation: Rotation::Left,
            coordinate: shift + 3,
            successor: Some(next_index + 1),
        },
        DroppedBlock {
            block: Block::L,
            rotation: Rotation::Right,
            coordinate: shift + 2,
            successor: Some(next_index + 2),
        },
        DroppedBlock {
            block: Block::T,
            rotation: Rotation::None,
            coordinate: shift,
            successor: Some(next_index + 3),
        },
        DroppedBlock {
            block: Block::O,
            rotation: Rotation::Half,
            coordinate: shift,
            successor: Some(next_index + 4),
        },
        DroppedBlock {
            block: Block::T,
            rotation: Rotation::Half,
            coordinate: shift,
            successor: Some(next_index + 5),
        },
        DroppedBlock {
            block: Block::J,
            rotation: Rotation::Right,
            coordinate: shift + 2,
            successor: Some(next_index + 6),
        },
        DroppedBlock {
            block: Block::I,
            rotation: Rotation::Left,
            coordinate: shift + 3,
            successor: None,
        },
    ]
}

pub fn d(shift: usize, next_index: usize) -> Vec<DroppedBlock> {
    vec![
        DroppedBlock {
            block: Block::J,
            rotation: Rotation::Right,
            coordinate: shift,
            successor: Some(next_index + 1),
        },
        DroppedBlock {
            block: Block::J,
            rotation: Rotation::Left,
            coordinate: shift + 1,
            successor: Some(next_index + 2),
        },
        DroppedBlock {
            block: Block::L,
            rotation: Rotation::Right,
            coordinate: shift + 4,
            successor: Some(next_index + 3),
        },
        DroppedBlock {
            block: Block::I,
            rotation: Rotation::None,
            coordinate: shift,
            successor: Some(next_index + 4),
        },
        DroppedBlock {
            block: Block::I,
            rotation: Rotation::None,
            coordinate: shift + 1,
            successor: Some(next_index + 5),
        },
        DroppedBlock {
            block: Block::L,
            rotation: Rotation::Left,
            coordinate: shift + 1,
            successor: Some(next_index + 6),
        },
        DroppedBlock {
            block: Block::L,
            rotation: Rotation::Right,
            coordinate: shift,
            successor: Some(next_index + 7),
        },
        DroppedBlock {
            block: Block::O,
            rotation: Rotation::None,
            coordinate: shift + 6,
            successor: Some(next_index + 8),
        },
        DroppedBlock {
            block: Block::O,
            rotation: Rotation::Right,
            coordinate: shift + 6,
            successor: Some(next_index + 9),
        },
        DroppedBlock {
            block: Block::J,
            rotation: Rotation::Right,
            coordinate: shift + 4,
            successor: None,
        },
    ]
}

pub fn e(shift: usize, next_index: usize) -> Vec<DroppedBlock> {
    vec![
        DroppedBlock {
            block: Block::L,
            rotation: Rotation::Left,
            coordinate: shift + 4,
            successor: Some(next_index + 1),
        },
        DroppedBlock {
            block: Block::I,
            rotation: Rotation::Right,
            coordinate: shift,
            successor: Some(next_index + 2),
        },
        DroppedBlock {
            block: Block::I,
            rotation: Rotation::Right,
            coordinate: shift + 2,
            successor: Some(next_index + 3),
        },
        DroppedBlock {
            block: Block::S,
            rotation: Rotation::Half,
            coordinate: shift,
            successor: Some(next_index + 4),
        },
        DroppedBlock {
            block: Block::J,
            rotation: Rotation::Right,
            coordinate: shift + 1,
            successor: Some(next_index + 5),
        },
        DroppedBlock {
            block: Block::J,
            rotation: Rotation::Left,
            coordinate: shift + 2,
            successor: Some(next_index + 6),
        },
        DroppedBlock {
            block: Block::I,
            rotation: Rotation::None,
            coordinate: shift,
            successor: Some(next_index + 7),
        },
        DroppedBlock {
            block: Block::Z,
            rotation: Rotation::Half,
            coordinate: shift,
            successor: Some(next_index + 8),
        },
        DroppedBlock {
            block: Block::I,
            rotation: Rotation::Right,
            coordinate: shift + 2,
            successor: Some(next_index + 9),
        },
        DroppedBlock {
            block: Block::I,
            rotation: Rotation::Left,
            coordinate: shift,
            successor: Some(next_index + 10),
        },
        DroppedBlock {
            block: Block::J,
            rotation: Rotation::Left,
            coordinate: shift + 4,
            successor: None,
        },
    ]
}

pub fn f(shift: usize, next_index: usize) -> Vec<DroppedBlock> {
    vec![
        DroppedBlock {
            block: Block::J,
            rotation: Rotation::None,
            coordinate: shift,
            successor: Some(next_index + 1),
        },
        DroppedBlock {
            block: Block::I,
            rotation: Rotation::Right,
            coordinate: shift + 1,
            successor: Some(next_index + 2),
        },
        DroppedBlock {
            block: Block::J,
            rotation: Rotation::Left,
            coordinate: shift + 3,
            successor: Some(next_index + 3),
        },
        DroppedBlock {
            block: Block::I,
            rotation: Rotation::None,
            coordinate: shift,
            successor: Some(next_index + 4),
        },
        DroppedBlock {
            block: Block::Z,
            rotation: Rotation::Half,
            coordinate: shift,
            successor: Some(next_index + 5),
        },
        DroppedBlock {
            block: Block::I,
            rotation: Rotation::Right,
            coordinate: shift + 1,
            successor: Some(next_index + 6),
        },
        DroppedBlock {
            block: Block::L,
            rotation: Rotation::Right,
            coordinate: shift,
            successor: Some(next_index + 7),
        },
        DroppedBlock {
            block: Block::J,
            rotation: Rotation::Left,
            coordinate: shift + 3,
            successor: None,
        },
    ]
}

pub fn g(shift: usize, next_index: usize) -> Vec<DroppedBlock> {
    vec![
        DroppedBlock {
            block: Block::I,
            rotation: Rotation::Right,
            coordinate: shift + 2,
            successor: Some(next_index + 1),
        },
        DroppedBlock {
            block: Block::Z,
            rotation: Rotation::None,
            coordinate: shift,
            successor: Some(next_index + 2),
        },
        DroppedBlock {
            block: Block::O,
            rotation: Rotation::Half,
            coordinate: shift,
            successor: Some(next_index + 3),
        },
        DroppedBlock {
            block: Block::S,
            rotation: Rotation::None,
            coordinate: shift,
            successor: Some(next_index + 4),
        },
        DroppedBlock {
            block: Block::L,
            rotation: Rotation::Half,
            coordinate: shift + 5,
            successor: Some(next_index + 5),
        },
        DroppedBlock {
            block: Block::L,
            rotation: Rotation::Right,
            coordinate: shift + 4,
            successor: Some(next_index + 6),
        },
        DroppedBlock {
            block: Block::Z,
            rotation: Rotation::Half,
            coordinate: shift + 2,
            successor: Some(next_index + 7),
        },
        DroppedBlock {
            block: Block::T,
            rotation: Rotation::None,
            coordinate: shift + 4,
            successor: None,
        },
    ]
}

pub fn h(shift: usize, next_index: usize) -> Vec<DroppedBlock> {
    vec![
        DroppedBlock {
            block: Block::O,
            rotation: Rotation::None,
            coordinate: shift,
            successor: Some(next_index + 1),
        },
        DroppedBlock {
            block: Block::O,
            rotation: Rotation::Right,
            coordinate: shift + 6,
            successor: Some(next_index + 2),
        },
        DroppedBlock {
            block: Block::I,
            rotation: Rotation::None,
            coordinate: shift + 7,
            successor: Some(next_index + 3),
        },
        DroppedBlock {
            block: Block::J,
            rotation: Rotation::Left,
            coordinate: shift + 4,
            successor: Some(next_index + 4),
        },
        DroppedBlock {
            block: Block::L,
            rotation: Rotation::Left,
            coordinate: shift + 4,
            successor: Some(next_index + 5),
        },
        DroppedBlock {
            block: Block::O,
            rotation: Rotation::None,
            coordinate: shift + 6,
            successor: Some(next_index + 6),
        },
        DroppedBlock {
            block: Block::L,
            rotation: Rotation::Right,
            coordinate: shift + 1,
            successor: Some(next_index + 7),
        },
        DroppedBlock {
            block: Block::I,
            rotation: Rotation::None,
            coordinate: shift,
            successor: Some(next_index + 8),
        },
        DroppedBlock {
            block: Block::J,
            rotation: Rotation::Right,
            coordinate: shift + 1,
            successor: Some(next_index + 9),
        },
        DroppedBlock {
            block: Block::O,
            rotation: Rotation::Half,
            coordinate: shift,
            successor: None,
        },
    ]
}

pub fn i(shift: usize, next_index: usize) -> Vec<DroppedBlock> {
    vec![
        DroppedBlock {
            block: Block::L,
            rotation: Rotation::Left,
            coordinate: shift + 2,
            successor: Some(next_index + 1),
        },
        DroppedBlock {
            block: Block::S,
            rotation: Rotation::None,
            coordinate: shift + 2,
            successor: Some(next_index + 2),
        },
        DroppedBlock {
            block: Block::T,
            rotation: Rotation::Left,
            coordinate: shift + 2,
            successor: Some(next_index + 3),
        },
        DroppedBlock {
            block: Block::T,
            rotation: Rotation::Right,
            coordinate: shift + 3,
            successor: Some(next_index + 4),
        },
        DroppedBlock {
            block: Block::S,
            rotation: Rotation::Half,
            coordinate: shift + 2,
            successor: Some(next_index + 5),
        },
        DroppedBlock {
            block: Block::L,
            rotation: Rotation::Right,
            coordinate: shift + 2,
            successor: Some(next_index + 6),
        },
        DroppedBlock {
            block: Block::I,
            rotation: Rotation::None,
            coordinate: shift + 5,
            successor: Some(next_index + 7),
        },
        DroppedBlock {
            block: Block::I,
            rotation: Rotation::Half,
            coordinate: shift + 5,
            successor: None,
        },
    ]
}

pub fn j(shift: usize, next_index: usize) -> Vec<DroppedBlock> {
    vec![
        DroppedBlock {
            block: Block::O,
            rotation: Rotation::None,
            coordinate: shift + 5,
            successor: Some(next_index + 1),
        },
        DroppedBlock {
            block: Block::O,
            rotation: Rotation::Right,
            coordinate: shift + 3,
            successor: Some(next_index + 2),
        },
        DroppedBlock {
            block: Block::O,
            rotation: Rotation::None,
            coordinate: shift + 1,
            successor: Some(next_index + 3),
        },
        DroppedBlock {
            block: Block::T,
            rotation: Rotation::Left,
            coordinate: shift,
            successor: Some(next_index + 4),
        },
        DroppedBlock {
            block: Block::T,
            rotation: Rotation::Right,
            coordinate: shift + 6,
            successor: Some(next_index + 5),
        },
        DroppedBlock {
            block: Block::Z,
            rotation: Rotation::Right,
            coordinate: shift + 6,
            successor: Some(next_index + 6),
        },
        DroppedBlock {
            block: Block::I,
            rotation: Rotation::Left,
            coordinate: shift + 3,
            successor: Some(next_index + 7),
        },
        DroppedBlock {
            block: Block::I,
            rotation: Rotation::Right,
            coordinate: shift,
            successor: Some(next_index + 8),
        },
        DroppedBlock {
            block: Block::I,
            rotation: Rotation::Right,
            coordinate: shift,
            successor: Some(next_index + 9),
        },
        DroppedBlock {
            block: Block::J,
            rotation: Rotation::Right,
            coordinate: shift + 4,
            successor: Some(next_index + 10),
        },
        DroppedBlock {
            block: Block::J,
            rotation: Rotation::Left,
            coordinate: shift + 5,
            successor: None,
        },
    ]
}

pub fn k(shift: usize, next_index: usize) -> Vec<DroppedBlock> {
    vec![
        DroppedBlock {
            block: Block::S,
            rotation: Rotation::Left,
            coordinate: shift + 4,
            successor: Some(next_index + 1),
        },
        DroppedBlock {
            block: Block::O,
            rotation: Rotation::Half,
            coordinate: shift,
            successor: Some(next_index + 2),
        },
        DroppedBlock {
            block: Block::L,
            rotation: Rotation::None,
            coordinate: shift,
            successor: Some(next_index + 3),
        },
        DroppedBlock {
            block: Block::J,
            rotation: Rotation::Left,
            coordinate: shift + 1,
            successor: Some(next_index + 4),
        },
        DroppedBlock {
            block: Block::S,
            rotation: Rotation::Right,
            coordinate: shift + 3,
            successor: Some(next_index + 5),
        },
        DroppedBlock {
            block: Block::Z,
            rotation: Rotation::Right,
            coordinate: shift + 4,
            successor: Some(next_index + 6),
        },
        DroppedBlock {
            block: Block::Z,
            rotation: Rotation::None,
            coordinate: shift,
            successor: Some(next_index + 7),
        },
        DroppedBlock {
            block: Block::O,
            rotation: Rotation::None,
            coordinate: shift,
            successor: None,
        },
    ]
}

pub fn l(shift: usize, next_index: usize) -> Vec<DroppedBlock> {
    vec![
        DroppedBlock {
            block: Block::I,
            rotation: Rotation::Left,
            coordinate: shift + 3,
            successor: Some(next_index + 1),
        },
        DroppedBlock {
            block: Block::L,
            rotation: Rotation::Right,
            coordinate: shift + 2,
            successor: Some(next_index + 2),
        },
        DroppedBlock {
            block: Block::J,
            rotation: Rotation::Left,
            coordinate: shift + 5,
            successor: Some(next_index + 3),
        },
        DroppedBlock {
            block: Block::O,
            rotation: Rotation::None,
            coordinate: shift,
            successor: Some(next_index + 4),
        },
        DroppedBlock {
            block: Block::L,
            rotation: Rotation::None,
            coordinate: shift,
            successor: Some(next_index + 5),
        },
        DroppedBlock {
            block: Block::I,
            rotation: Rotation::Half,
            coordinate: shift + 1,
            successor: Some(next_index + 6),
        },
        DroppedBlock {
            block: Block::J,
            rotation: Rotation::Half,
            coordinate: shift,
            successor: None,
        },
    ]
}

pub fn m(shift: usize, next_index: usize) -> Vec<DroppedBlock> {
    vec![
        DroppedBlock {
            block: Block::L,
            rotation: Rotation::None,
            coordinate: shift,
            successor: Some(next_index + 1),
        },
        DroppedBlock {
            block: Block::L,
            rotation: Rotation::Half,
            coordinate: shift,
            successor: Some(next_index + 2),
        },
        DroppedBlock {
            block: Block::J,
            rotation: Rotation::Right,
            coordinate: shift,
            successor: Some(next_index + 3),
        },
        DroppedBlock {
            block: Block::S,
            rotation: Rotation::Right,
            coordinate: shift,
            successor: Some(next_index + 4),
        },
        DroppedBlock {
            block: Block::L,
            rotation: Rotation::Half,
            coordinate: shift + 2,
            successor: Some(next_index + 5),
        },
        DroppedBlock {
            block: Block::Z,
            rotation: Rotation::None,
            coordinate: shift + 1,
            successor: Some(next_index + 6),
        },
        DroppedBlock {
            block: Block::J,
            rotation: Rotation::None,
            coordinate: shift + 6,
            successor: Some(next_index + 7),
        },
        DroppedBlock {
            block: Block::J,
            rotation: Rotation::Half,
            coordinate: shift + 6,
            successor: Some(next_index + 8),
        },
        DroppedBlock {
            block: Block::L,
            rotation: Rotation::Left,
            coordinate: shift + 5,
            successor: Some(next_index + 9),
        },
        DroppedBlock {
            block: Block::J,
            rotation: Rotation::Half,
            coordinate: shift + 4,
            successor: Some(next_index + 10),
        },
        DroppedBlock {
            block: Block::Z,
            rotation: Rotation::Left,
            coordinate: shift + 6,
            successor: Some(next_index + 11),
        },
        DroppedBlock {
            block: Block::S,
            rotation: Rotation::None,
            coordinate: shift + 4,
            successor: None,
        },
    ]
}

pub fn n(shift: usize, next_index: usize) -> Vec<DroppedBlock> {
    vec![
        DroppedBlock {
            block: Block::L,
            rotation: Rotation::None,
            coordinate: shift,
            successor: Some(next_index + 1),
        },
        DroppedBlock {
            block: Block::L,
            rotation: Rotation::Half,
            coordinate: shift,
            successor: Some(next_index + 2),
        },
        DroppedBlock {
            block: Block::J,
            rotation: Rotation::Right,
            coordinate: shift,
            successor: Some(next_index + 3),
        },
        DroppedBlock {
            block: Block::S,
            rotation: Rotation::Right,
            coordinate: shift,
            successor: Some(next_index + 4),
        },
        DroppedBlock {
            block: Block::L,
            rotation: Rotation::Half,
            coordinate: shift + 2,
            successor: Some(next_index + 5),
        },
        DroppedBlock {
            block: Block::Z,
            rotation: Rotation::None,
            coordinate: shift + 1,
            successor: Some(next_index + 6),
        },
        DroppedBlock {
            block: Block::Z,
            rotation: Rotation::None,
            coordinate: shift + 4,
            successor: Some(next_index + 7),
        },
        DroppedBlock {
            block: Block::S,
            rotation: Rotation::Right,
            coordinate: shift + 6,
            successor: Some(next_index + 8),
        },
        DroppedBlock {
            block: Block::L,
            rotation: Rotation::None,
            coordinate: shift + 4,
            successor: Some(next_index + 9),
        },
        DroppedBlock {
            block: Block::J,
            rotation: Rotation::Left,
            coordinate: shift + 5,
            successor: Some(next_index + 10),
        },
        DroppedBlock {
            block: Block::L,
            rotation: Rotation::None,
            coordinate: shift + 6,
            successor: Some(next_index + 11),
        },
        DroppedBlock {
            block: Block::L,
            rotation: Rotation::Half,
            coordinate: shift + 6,
            successor: None,
        },
    ]
}

pub fn o(shift: usize, next_index: usize) -> Vec<DroppedBlock> {
    vec![
        DroppedBlock {
            block: Block::S,
            rotation: Rotation::None,
            coordinate: shift + 4,
            successor: Some(next_index + 1),
        },
        DroppedBlock {
            block: Block::O,
            rotation: Rotation::Half,
            coordinate: shift + 6,
            successor: Some(next_index + 2),
        },
        DroppedBlock {
            block: Block::O,
            rotation: Rotation::Left,
            coordinate: shift + 6,
            successor: Some(next_index + 3),
        },
        DroppedBlock {
            block: Block::Z,
            rotation: Rotation::None,
            coordinate: shift + 4,
            successor: Some(next_index + 4),
        },
        DroppedBlock {
            block: Block::Z,
            rotation: Rotation::None,
            coordinate: shift + 1,
            successor: Some(next_index + 5),
        },
        DroppedBlock {
            block: Block::O,
            rotation: Rotation::None,
            coordinate: shift,
            successor: Some(next_index + 6),
        },
        DroppedBlock {
            block: Block::O,
            rotation: Rotation::None,
            coordinate: shift,
            successor: Some(next_index + 7),
        },
        DroppedBlock {
            block: Block::S,
            rotation: Rotation::None,
            coordinate: shift + 1,
            successor: None,
        },
    ]
}

pub fn p(shift: usize, next_index: usize) -> Vec<DroppedBlock> {
    vec![
        DroppedBlock {
            block: Block::L,
            rotation: Rotation::None,
            coordinate: shift,
            successor: Some(next_index + 1),
        },
        DroppedBlock {
            block: Block::L,
            rotation: Rotation::Right,
            coordinate: shift + 1,
            successor: Some(next_index + 2),
        },
        DroppedBlock {
            block: Block::O,
            rotation: Rotation::Right,
            coordinate: shift,
            successor: Some(next_index + 3),
        },
        DroppedBlock {
            block: Block::I,
            rotation: Rotation::Right,
            coordinate: shift + 2,
            successor: Some(next_index + 4),
        },
        DroppedBlock {
            block: Block::O,
            rotation: Rotation::Half,
            coordinate: shift,
            successor: Some(next_index + 5),
        },
        DroppedBlock {
            block: Block::S,
            rotation: Rotation::None,
            coordinate: shift + 4,
            successor: Some(next_index + 6),
        },
        DroppedBlock {
            block: Block::I,
            rotation: Rotation::Right,
            coordinate: shift,
            successor: Some(next_index + 7),
        },
        DroppedBlock {
            block: Block::Z,
            rotation: Rotation::Half,
            coordinate: shift + 4,
            successor: None,
        },
    ]
}

pub fn q(shift: usize, next_index: usize) -> Vec<DroppedBlock> {
    vec![
        DroppedBlock {
            block: Block::I,
            rotation: Rotation::Left,
            coordinate: shift + 2,
            successor: Some(next_index + 1),
        },
        DroppedBlock {
            block: Block::J,
            rotation: Rotation::Left,
            coordinate: shift + 5,
            successor: Some(next_index + 2),
        },
        DroppedBlock {
            block: Block::J,
            rotation: Rotation::Right,
            coordinate: shift + 2,
            successor: Some(next_index + 3),
        },
        DroppedBlock {
            block: Block::J,
            rotation: Rotation::Half,
            coordinate: shift + 1,
            successor: Some(next_index + 4),
        },
        DroppedBlock {
            block: Block::Z,
            rotation: Rotation::Left,
            coordinate: shift,
            successor: Some(next_index + 5),
        },
        DroppedBlock {
            block: Block::S,
            rotation: Rotation::None,
            coordinate: shift + 5,
            successor: Some(next_index + 6),
        },
        DroppedBlock {
            block: Block::L,
            rotation: Rotation::Right,
            coordinate: shift + 5,
            successor: Some(next_index + 7),
        },
        DroppedBlock {
            block: Block::O,
            rotation: Rotation::Half,
            coordinate: shift + 5,
            successor: Some(next_index + 8),
        },
        DroppedBlock {
            block: Block::L,
            rotation: Rotation::Half,
            coordinate: shift + 1,
            successor: Some(next_index + 9),
        },
        DroppedBlock {
            block: Block::I,
            rotation: Rotation::Left,
            coordinate: shift + 2,
            successor: None,
        },
    ]
}

pub fn r(shift: usize, next_index: usize) -> Vec<DroppedBlock> {
    vec![
        DroppedBlock {
            block: Block::L,
            rotation: Rotation::None,
            coordinate: shift,
            successor: Some(next_index + 1),
        },
        DroppedBlock {
            block: Block::L,
            rotation: Rotation::Right,
            coordinate: shift + 1,
            successor: Some(next_index + 2),
        },
        DroppedBlock {
            block: Block::S,
            rotation: Rotation::Right,
            coordinate: shift + 4,
            successor: Some(next_index + 3),
        },
        DroppedBlock {
            block: Block::I,
            rotation: Rotation::Right,
            coordinate: shift + 2,
            successor: Some(next_index + 4),
        },
        DroppedBlock {
            block: Block::O,
            rotation: Rotation::Half,
            coordinate: shift,
            successor: Some(next_index + 5),
        },
        DroppedBlock {
            block: Block::S,
            rotation: Rotation::None,
            coordinate: shift + 4,
            successor: Some(next_index + 6),
        },
        DroppedBlock {
            block: Block::Z,
            rotation: Rotation::None,
            coordinate: shift + 4,
            successor: Some(next_index + 7),
        },
        DroppedBlock {
            block: Block::O,
            rotation: Rotation::Half,
            coordinate: shift,
            successor: Some(next_index + 8),
        },
        DroppedBlock {
            block: Block::I,
            rotation: Rotation::Left,
            coordinate: shift,
            successor: None,
        },
    ]
}

pub fn s(shift: usize, next_index: usize) -> Vec<DroppedBlock> {
    vec![
        DroppedBlock {
            block: Block::T,
            rotation: Rotation::Half,
            coordinate: shift + 4,
            successor: Some(next_index + 1),
        },
        DroppedBlock {
            block: Block::S,
            rotation: Rotation::Half,
            coordinate: shift + 2,
            successor: Some(next_index + 2),
        },
        DroppedBlock {
            block: Block::S,
            rotation: Rotation::None,
            coordinate: shift,
            successor: Some(next_index + 3),
        },
        DroppedBlock {
            block: Block::O,
            rotation: Rotation::Right,
            coordinate: shift + 6,
            successor: Some(next_index + 4),
        },
        DroppedBlock {
            block: Block::T,
            rotation: Rotation::Half,
            coordinate: shift + 4,
            successor: Some(next_index + 5),
        },
        DroppedBlock {
            block: Block::S,
            rotation: Rotation::None,
            coordinate: shift + 2,
            successor: Some(next_index + 6),
        },
        DroppedBlock {
            block: Block::T,
            rotation: Rotation::None,
            coordinate: shift,
            successor: Some(next_index + 7),
        },
        DroppedBlock {
            block: Block::O,
            rotation: Rotation::Half,
            coordinate: shift,
            successor: Some(next_index + 8),
        },
        DroppedBlock {
            block: Block::Z,
            rotation: Rotation::None,
            coordinate: shift + 1,
            successor: Some(next_index + 9),
        },
        DroppedBlock {
            block: Block::Z,
            rotation: Rotation::Half,
            coordinate: shift + 3,
            successor: Some(next_index + 10),
        },
        DroppedBlock {
            block: Block::T,
            rotation: Rotation::None,
            coordinate: shift + 5,
            successor: None,
        },
    ]
}

pub fn t(shift: usize, next_index: usize) -> Vec<DroppedBlock> {
    vec![
        DroppedBlock {
            block: Block::J,
            rotation: Rotation::None,
            coordinate: shift + 3,
            successor: Some(next_index + 1),
        },
        DroppedBlock {
            block: Block::J,
            rotation: Rotation::Half,
            coordinate: shift + 3,
            successor: Some(next_index + 2),
        },
        DroppedBlock {
            block: Block::O,
            rotation: Rotation::None,
            coordinate: shift + 3,
            successor: Some(next_index + 3),
        },
        DroppedBlock {
            block: Block::L,
            rotation: Rotation::Left,
            coordinate: shift + 1,
            successor: Some(next_index + 4),
        },
        DroppedBlock {
            block: Block::L,
            rotation: Rotation::Right,
            coordinate: shift,
            successor: Some(next_index + 5),
        },
        DroppedBlock {
            block: Block::J,
            rotation: Rotation::Right,
            coordinate: shift + 4,
            successor: Some(next_index + 6),
        },
        DroppedBlock {
            block: Block::J,
            rotation: Rotation::Left,
            coordinate: shift + 5,
            successor: None,
        },
    ]
}

pub fn u(shift: usize, next_index: usize) -> Vec<DroppedBlock> {
    vec![
        DroppedBlock {
            block: Block::Z,
            rotation: Rotation::Half,
            coordinate: shift,
            successor: Some(next_index + 1),
        },
        DroppedBlock {
            block: Block::S,
            rotation: Rotation::Half,
            coordinate: shift + 5,
            successor: Some(next_index + 2),
        },
        DroppedBlock {
            block: Block::S,
            rotation: Rotation::Left,
            coordinate: shift + 2,
            successor: Some(next_index + 3),
        },
        DroppedBlock {
            block: Block::Z,
            rotation: Rotation::Right,
            coordinate: shift + 4,
            successor: Some(next_index + 4),
        },
        DroppedBlock {
            block: Block::O,
            rotation: Rotation::Half,
            coordinate: shift,
            successor: Some(next_index + 5),
        },
        DroppedBlock {
            block: Block::J,
            rotation: Rotation::None,
            coordinate: shift,
            successor: Some(next_index + 6),
        },
        DroppedBlock {
            block: Block::J,
            rotation: Rotation::Half,
            coordinate: shift,
            successor: Some(next_index + 7),
        },
        DroppedBlock {
            block: Block::O,
            rotation: Rotation::Half,
            coordinate: shift + 6,
            successor: Some(next_index + 8),
        },
        DroppedBlock {
            block: Block::L,
            rotation: Rotation::None,
            coordinate: shift + 6,
            successor: Some(next_index + 9),
        },
        DroppedBlock {
            block: Block::L,
            rotation: Rotation::Half,
            coordinate: shift + 6,
            successor: None,
        },
    ]
}

pub fn v(shift: usize, next_index: usize) -> Vec<DroppedBlock> {
    vec![
        DroppedBlock {
            block: Block::O,
            rotation: Rotation::Half,
            coordinate: shift + 3,
            successor: Some(next_index + 1),
        },
        DroppedBlock {
            block: Block::T,
            rotation: Rotation::Left,
            coordinate: shift + 2,
            successor: Some(next_index + 2),
        },
        DroppedBlock {
            block: Block::T,
            rotation: Rotation::Left,
            coordinate: shift + 1,
            successor: Some(next_index + 3),
        },
        DroppedBlock {
            block: Block::T,
            rotation: Rotation::Left,
            coordinate: shift,
            successor: Some(next_index + 4),
        },
        DroppedBlock {
            block: Block::T,
            rotation: Rotation::Right,
            coordinate: shift + 4,
            successor: Some(next_index + 5),
        },
        DroppedBlock {
            block: Block::T,
            rotation: Rotation::Right,
            coordinate: shift + 5,
            successor: Some(next_index + 6),
        },
        DroppedBlock {
            block: Block::T,
            rotation: Rotation::Right,
            coordinate: shift + 6,
            successor: None,
        },
    ]
}

pub fn w(shift: usize, next_index: usize) -> Vec<DroppedBlock> {
    vec![
        DroppedBlock {
            block: Block::O,
            rotation: Rotation::Half,
            coordinate: shift + 2,
            successor: Some(next_index + 1),
        },
        DroppedBlock {
            block: Block::S,
            rotation: Rotation::Right,
            coordinate: shift,
            successor: Some(next_index + 2),
        },
        DroppedBlock {
            block: Block::Z,
            rotation: Rotation::None,
            coordinate: shift,
            successor: Some(next_index + 3),
        },
        DroppedBlock {
            block: Block::J,
            rotation: Rotation::None,
            coordinate: shift,
            successor: Some(next_index + 4),
        },
        DroppedBlock {
            block: Block::J,
            rotation: Rotation::Half,
            coordinate: shift,
            successor: Some(next_index + 5),
        },
        DroppedBlock {
            block: Block::O,
            rotation: Rotation::None,
            coordinate: shift + 4,
            successor: Some(next_index + 6),
        },
        DroppedBlock {
            block: Block::I,
            rotation: Rotation::None,
            coordinate: shift + 3,
            successor: Some(next_index + 7),
        },
        DroppedBlock {
            block: Block::I,
            rotation: Rotation::None,
            coordinate: shift + 4,
            successor: Some(next_index + 8),
        },
        DroppedBlock {
            block: Block::Z,
            rotation: Rotation::Left,
            coordinate: shift + 6,
            successor: Some(next_index + 9),
        },
        DroppedBlock {
            block: Block::S,
            rotation: Rotation::Half,
            coordinate: shift + 5,
            successor: Some(next_index + 10),
        },
        DroppedBlock {
            block: Block::L,
            rotation: Rotation::None,
            coordinate: shift + 6,
            successor: Some(next_index + 11),
        },
        DroppedBlock {
            block: Block::L,
            rotation: Rotation::Half,
            coordinate: shift + 6,
            successor: None,
        },
    ]
}

pub fn x(shift: usize, next_index: usize) -> Vec<DroppedBlock> {
    vec![
        DroppedBlock {
            block: Block::L,
            rotation: Rotation::Left,
            coordinate: shift,
            successor: Some(next_index + 1),
        },
        DroppedBlock {
            block: Block::L,
            rotation: Rotation::Right,
            coordinate: shift + 1,
            successor: Some(next_index + 2),
        },
        DroppedBlock {
            block: Block::J,
            rotation: Rotation::Right,
            coordinate: shift + 5,
            successor: Some(next_index + 3),
        },
        DroppedBlock {
            block: Block::J,
            rotation: Rotation::Left,
            coordinate: shift + 4,
            successor: Some(next_index + 4),
        },
        DroppedBlock {
            block: Block::O,
            rotation: Rotation::Half,
            coordinate: shift + 3,
            successor: Some(next_index + 5),
        },
        DroppedBlock {
            block: Block::J,
            rotation: Rotation::Right,
            coordinate: shift + 1,
            successor: Some(next_index + 6),
        },
        DroppedBlock {
            block: Block::J,
            rotation: Rotation::Left,
            coordinate: shift,
            successor: Some(next_index + 7),
        },
        DroppedBlock {
            block: Block::L,
            rotation: Rotation::Left,
            coordinate: shift + 4,
            successor: Some(next_index + 8),
        },
        DroppedBlock {
            block: Block::L,
            rotation: Rotation::Right,
            coordinate: shift + 5,
            successor: None,
        },
    ]
}

pub fn y(shift: usize, next_index: usize) -> Vec<DroppedBlock> {
    vec![
        DroppedBlock {
            block: Block::O,
            rotation: Rotation::Half,
            coordinate: shift + 3,
            successor: Some(next_index + 1),
        },
        DroppedBlock {
            block: Block::O,
            rotation: Rotation::Right,
            coordinate: shift + 3,
            successor: Some(next_index + 2),
        },
        DroppedBlock {
            block: Block::O,
            rotation: Rotation::None,
            coordinate: shift + 2,
            successor: Some(next_index + 3),
        },
        DroppedBlock {
            block: Block::O,
            rotation: Rotation::None,
            coordinate: shift + 4,
            successor: Some(next_index + 4),
        },
        DroppedBlock {
            block: Block::S,
            rotation: Rotation::None,
            coordinate: shift + 5,
            successor: Some(next_index + 5),
        },
        DroppedBlock {
            block: Block::Z,
            rotation: Rotation::None,
            coordinate: shift,
            successor: None,
        },
    ]
}

pub fn z(shift: usize, next_index: usize) -> Vec<DroppedBlock> {
    vec![
        DroppedBlock {
            block: Block::I,
            rotation: Rotation::Right,
            coordinate: shift,
            successor: Some(next_index + 1),
        },
        DroppedBlock {
            block: Block::I,
            rotation: Rotation::Right,
            coordinate: shift,
            successor: Some(next_index + 2),
        },
        DroppedBlock {
            block: Block::J,
            rotation: Rotation::Right,
            coordinate: shift + 4,
            successor: Some(next_index + 3),
        },
        DroppedBlock {
            block: Block::J,
            rotation: Rotation::Left,
            coordinate: shift + 5,
            successor: Some(next_index + 4),
        },
        DroppedBlock {
            block: Block::S,
            rotation: Rotation::Half,
            coordinate: shift + 1,
            successor: Some(next_index + 5),
        },
        DroppedBlock {
            block: Block::S,
            rotation: Rotation::None,
            coordinate: shift + 3,
            successor: Some(next_index + 6),
        },
        DroppedBlock {
            block: Block::O,
            rotation: Rotation::None,
            coordinate: shift + 5,
            successor: Some(next_index + 7),
        },
        DroppedBlock {
            block: Block::L,
            rotation: Rotation::Left,
            coordinate: shift + 2,
            successor: Some(next_index + 8),
        },
        DroppedBlock {
            block: Block::L,
            rotation: Rotation::Right,
            coordinate: shift + 1,
            successor: None,
        },
    ]
}

pub fn star(shift: usize, next_index: usize) -> Vec<DroppedBlock> {
    vec![
        DroppedBlock {
            block: Block::Z,
            rotation: Rotation::Left,
            coordinate: shift + 1,
            successor: Some(next_index + 1),
        },
        DroppedBlock {
            block: Block::J,
            rotation: Rotation::Left,
            coordinate: shift + 1,
            successor: Some(next_index + 2),
        },
        DroppedBlock {
            block: Block::I,
            rotation: Rotation::Left,
            coordinate: shift,
            successor: Some(next_index + 3),
        },
        DroppedBlock {
            block: Block::S,
            rotation: Rotation::Right,
            coordinate: shift + 5,
            successor: Some(next_index + 4),
        },
        DroppedBlock {
            block: Block::T,
            rotation: Rotation::Left,
            coordinate: shift + 4,
            successor: Some(next_index + 5),
        },
        DroppedBlock {
            block: Block::T,
            rotation: Rotation::None,
            coordinate: shift + 5,
            successor: Some(next_index + 6),
        },
        DroppedBlock {
            block: Block::I,
            rotation: Rotation::Right,
            coordinate: shift + 2,
            successor: Some(next_index + 7),
        },
        DroppedBlock {
            block: Block::O,
            rotation: Rotation::None,
            coordinate: shift + 3,
            successor: None,
        },
    ]
}
