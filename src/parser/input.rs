#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Block {
    Grid,
    Model,
    RockFluid,
    Initial,
    Numerical,
    Run,
}

#[derive(Debug)]
pub struct InputBlock {
    pub block: Block,
    pub lines: Vec<String>,
}

fn block_from_line(line: &str) -> Option<Block> {
    let word = line
        .trim()
        .split_whitespace()
        .next()?
        .strip_prefix('*')
        .unwrap_or(line);

    match word.to_uppercase().as_str() {
        "GRID" => Some(Block::Grid),
        "MODEL" => Some(Block::Model),
        "ROCKFLUID" => Some(Block::RockFluid),
        "INITIAL" => Some(Block::Initial),
        "NUMERICAL" => Some(Block::Numerical),
        "RUN" => Some(Block::Run),
        _ => None,
    }
}

fn is_commentary_line(line: &str) -> bool {
    line.trim_start().starts_with("**")
}

fn is_empty_line(line: &str) -> bool {
    line.trim().is_empty()
}

pub fn parse_input_text(input_text: &str) -> Vec<InputBlock> {
    let mut blocks: Vec<InputBlock> = Vec::new();
    let mut current_block: Option<InputBlock> = None;

    for line in input_text.lines() {
        if let Some(block) = block_from_line(line) {
            if let Some(current) = current_block.take() {
                blocks.push(current);
            }
            current_block = Some(InputBlock {
                block,
                lines: Vec::new(),
            });
        }

        if let Some(ref mut current) = current_block {
            if is_commentary_line(line) {
                continue;
            }

            if !is_empty_line(line) {
                current.lines.push(line.trim().to_string());
            }
        }
    }

    if let Some(last_block) = current_block {
        blocks.push(last_block);
    }

    blocks
}