use crate::tetris::{Block, Rotation};

type World = Vec<Vec<bool>>;
const WORLD_HEIGHT: usize = 8;

pub fn tetris2image(instructions: String) {}

pub fn drop_piece(piece: Block, rotation: Rotation, coordinate: usize, world: &mut World) {
    let piece_coordinates: Vec<(usize, usize)> = get_piece_coordinates(piece, rotation)
        .iter()
        .map(|(x, y)| (x + coordinate, y + WORLD_HEIGHT))
        .collect();

    let mut drop_height = 0;

    // Check if we can drop it one space further down
    let mut hit_something = piece_coordinates
        .iter()
        .any(|(x, y)| world[*x][*y - drop_height - 1]);

    while !hit_something && drop_height < WORLD_HEIGHT {
        drop_height += 1;
        hit_something = piece_coordinates
            .iter()
            .any(|(x, y)| world[*x][*y - drop_height - 1]);
    }

    for (x, y) in piece_coordinates {
        world[x][y - drop_height] = true;
    }
}

pub fn get_piece_coordinates(piece: Block, rotation: Rotation) -> Vec<(usize, usize)> {
    match (piece, rotation) {
        (Block::I, Rotation::None) | (Block::I, Rotation::Half) => {
            vec![(0, 0), (0, 1), (0, 2), (0, 3)]
        }
        (Block::I, Rotation::Right) | (Block::I, Rotation::Left) => {
            vec![(0, 0), (1, 0), (2, 0), (3, 0)]
        }
        (Block::L, Rotation::None) => vec![(0, 0), (1, 0), (0, 1), (0, 2)],
        (Block::L, Rotation::Right) => vec![(0, 0), (1, 0), (1, 1), (1, 2)],
        (Block::L, Rotation::Half) => vec![(0, 2), (1, 2), (1, 1), (1, 0)],
        (Block::L, Rotation::Left) => vec![(0, 0), (1, 0), (2, 0), (2, 1)],
        (Block::S, Rotation::None) | (Block::S, Rotation::Half) => {
            vec![(0, 0), (1, 0), (1, 1), (2, 1)]
        }
        (Block::S, Rotation::Right) | (Block::S, Rotation::Left) => {
            vec![(1, 0), (1, 1), (0, 1), (0, 2)]
        }
        (Block::Z, Rotation::None) | (Block::Z, Rotation::Half) => {
            vec![(0, 1), (1, 1), (1, 0), (2, 0)]
        }
        (Block::Z, Rotation::Right) | (Block::Z, Rotation::Left) => {
            vec![(0, 0), (0, 1), (1, 1), (1, 2)]
        }
        (Block::J, Rotation::None) => vec![(0, 0), (1, 0), (1, 1), (1, 2)],
        (Block::J, Rotation::Right) => vec![(0, 0), (0, 1), (1, 0), (2, 0)],
        (Block::J, Rotation::Half) => vec![(0, 0), (0, 1), (0, 2), (1, 2)],
        (Block::J, Rotation::Left) => vec![(0, 1), (1, 1), (2, 1), (2, 0)],
        (Block::O, _) => vec![(0, 0), (1, 0), (0, 1), (1, 1)],
        (Block::T, Rotation::None) => vec![(0, 1), (1, 1), (1, 0), (2, 1)],
        (Block::T, Rotation::Right) => vec![(0, 1), (1, 1), (1, 0), (1, 2)],
        (Block::T, Rotation::Half) => vec![(0, 0), (1, 0), (1, 1), (2, 0)],
        (Block::T, Rotation::Left) => vec![(0, 0), (0, 1), (0, 2), (1, 1)],
    }
}

pub fn print(world: World) {
    for i in 0..WORLD_HEIGHT {
        for column in &world {
            if column[WORLD_HEIGHT - i - 1] {
                print!("#");
            } else {
                print!(".");
            }
        }
        println!()
    }
}
