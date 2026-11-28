//! typing test

use rand::RngExt;

#[derive(Debug)]
pub struct Test {
    pub material: String,
}

impl Test {
    pub fn new(material: String) -> Self {
        Self { material }
    }

    pub fn random() -> Self {
        let candidates = fixtures();
        let mut rng = rand::rng();
        let n: usize = rng.random_range(0..candidates.len());

        Self::new(candidates[n].clone())
    }
}

fn fixtures() -> [String; 4] {
    [
        String::from(
            "the quick brown fox jumps over the lazy dog while a small bird sings softly near the river and morning light fills the quiet forest with warmth and color",
        ),
        String::from(
            "people often learn new skills by practicing a little every day and staying curious about the world around them patience helps turn small efforts into lasting progress",
        ),
        String::from(
            "a gentle breeze moved through the garden as bright flowers opened beneath the sun and busy bees drifted from one sweet blossom to another all afternoon",
        ),
        String::from(
            "good ideas can appear when we slow down and pay attention to simple things a warm cup of tea a clear sky or a friendly conversation with someone nearby",
        ),
    ]
}
