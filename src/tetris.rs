use rand::{Rng, SeedableRng, rngs::StdRng};

#[derive(Debug, Clone)]
pub struct DroppedBlock {
    pub block: Block,
    pub rotation: Rotation,
    pub coordinate: usize,
    pub successor: Option<usize>,
}

#[derive(Debug, Clone, Copy)]
pub enum Rotation {
    None,
    Right,
    Half,
    Left,
}

impl Rotation {
    pub fn name(&self) -> &str {
        match self {
            Rotation::None => "None",
            Rotation::Right => "Right",
            Rotation::Half => "Half",
            Rotation::Left => "Left",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum Block {
    I,
    L,
    S,
    Z,
    J,
    O,
    T,
}

impl Block {
    pub fn name(&self) -> &str {
        match self {
            Block::I => "I",
            Block::L => "L",
            Block::S => "S",
            Block::Z => "Z",
            Block::J => "J",
            Block::O => "O",
            Block::T => "T",
        }
    }
}

pub fn get_drop_order_sequential(
    dropped_blocks: Vec<DroppedBlock>,
    starting_blocks: Vec<usize>,
) -> Vec<(Block, Rotation, usize)> {
    let mut drop_order = Vec::new();

    let mut active_blocks = starting_blocks.clone();

    while !active_blocks.is_empty() {
        let block_index = active_blocks.swap_remove(0);
        let block = &dropped_blocks[block_index];

        drop_order.push((block.block, block.rotation, block.coordinate));

        if let Some(successor) = block.successor {
            active_blocks.push(successor);
        }
    }

    drop_order
}

pub fn get_drop_order_random(
    dropped_blocks: Vec<DroppedBlock>,
    starting_blocks: Vec<usize>,
    seed: u64,
) -> Vec<(Block, Rotation, usize)> {
    let mut rng = StdRng::seed_from_u64(seed);

    let mut drop_order = Vec::new();

    let mut active_blocks = starting_blocks.clone();

    while !active_blocks.is_empty() {
        let random_next_index = rng.random_range(0..active_blocks.len());
        let block_index = active_blocks.swap_remove(random_next_index);
        let block = &dropped_blocks[block_index];

        drop_order.push((block.block, block.rotation, block.coordinate));

        if let Some(successor) = block.successor {
            active_blocks.push(successor);
        }
    }

    drop_order
}
