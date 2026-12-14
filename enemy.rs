#[derive(Clone, Copy, PartialEq, Debug)]
pub enum OpponentType {
    LowTackle,
    DivingTackle,
    HeavyLineman,
}

pub enum OpponentState {
    Active,
    KnockedBack { vx: f32, vy: f32 },
}

pub struct Opponent {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    kind: OpponentType,
    state: OpponentState,
}