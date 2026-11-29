use rand::prelude::*;

pub fn randomize() -> u8 {
    let mut rng = rand::rng();
    let number = rng.random_range(0..=100);

    return number;
}
