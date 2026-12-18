use sha2::{Digest, Sha256};

/// A reproducible byte stream for benchmark sampling, never for keys or secrets.
/// Domain and slot separation keep unrelated draws from perturbing other tasks.
pub(crate) struct Stream {
    state: Sha256,
    counter: u64,
}

impl Stream {
    pub fn new(seed: u64, domain: &str) -> Self {
        let state = Sha256::new()
            .chain_update(b"modelshot/generator/1")
            .chain_update(seed.to_le_bytes())
            .chain_update(domain.as_bytes());
        Self { state, counter: 0 }
    }

    pub fn next(&mut self) -> u64 {
        let bytes = self
            .state
            .clone()
            .chain_update(self.counter.to_le_bytes())
            .finalize();
        self.counter += 1;
        let mut word = [0; 8];
        word.copy_from_slice(&bytes[..8]);
        u64::from_le_bytes(word)
    }

    pub fn below(&mut self, bound: usize) -> usize {
        // Reject the incomplete interval at the low end to avoid modulo bias.
        let n = bound.max(1) as u64;
        let floor = n.wrapping_neg() % n;
        loop {
            let x = self.next();
            if x >= floor {
                return (x % n) as usize;
            }
        }
    }

    pub fn shuffle<T>(&mut self, values: &mut [T]) {
        for last in (1..values.len()).rev() {
            values.swap(self.below(last + 1), last);
        }
    }
}
