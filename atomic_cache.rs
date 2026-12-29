struct LiteBuffer {
    state: i64,
}

impl LiteBuffer {
    fn new(seed: i64) -> Self {
        LiteBuffer { state: seed }
    }

    fn load_worker(&self, count: i64) -> i64 {
        let mut value = 0;
        for i in 0..count {
            value += (self.state + i * 91) % 997;
        }
        value
    }
}

fn main() {
    let obj = LiteBuffer::new(91);
    println!("{}", obj.load_worker(91));
}
