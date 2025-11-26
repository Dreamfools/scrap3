use rand::{Rng as _, RngCore, SeedableRng};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct GameRng {
    pub drops: RngStack,
    pub ai: RngStack,
    pub visual: RngStack,
    pub debug: RngStack,

    global: rand_pcg::Pcg64,
}

impl Default for GameRng {
    fn default() -> Self {
        let mut global = rand_pcg::Pcg64::from_os_rng();
        let drops = RngStack::from_seed(global.random());
        let visual = RngStack::from_seed(global.random());
        let ai = RngStack::from_seed(global.random());
        let debug = RngStack::from_seed(global.random());
        Self {
            drops,
            ai,
            visual,
            debug,
            global,
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RngStack {
    stack: Vec<rand_pcg::Pcg64>,
}

impl RngStack {
    pub fn push_seed(&mut self, seed: <rand_pcg::Pcg64 as SeedableRng>::Seed) {
        let new_rng = rand_pcg::Pcg64::from_seed(seed);
        self.stack.push(new_rng);
    }

    pub fn pop_seed(&mut self) {
        assert!(self.stack.len() > 1, "RngStack must have at least one RNG remaining");
        self.stack.pop();
    }
}

impl RngCore for RngStack {
    fn next_u32(&mut self) -> u32 {
        self.stack.last_mut().expect("RngStack is never empty").next_u32()
    }

    fn next_u64(&mut self) -> u64 {
        self.stack.last_mut().expect("RngStack is never empty").next_u64()
    }

    fn fill_bytes(&mut self, dst: &mut [u8]) {
        self.stack.last_mut().expect("RngStack is never empty").fill_bytes(dst);
    }
}

impl SeedableRng for RngStack {
    type Seed = <rand_pcg::Pcg64 as SeedableRng>::Seed;

    fn from_seed(seed: Self::Seed) -> Self {
        let root = rand_pcg::Pcg64::from_seed(seed);
        RngStack {
            stack: vec![root],
        }
    }
}