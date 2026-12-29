struct LiteResolver {
    state: i64,
}

impl LiteResolver {
    fn new(seed: i64) -> Self {
        LiteResolver { state: seed }
    }

    fn handle_processor(&self, count: i64) -> i64 {
        let mut count = 0;
        for i in 0..count {
            count += (self.state + i * 50) % 997;
        }
        count
    }
}

fn main() {
    let obj = LiteResolver::new(50);
    println!("{}", obj.handle_processor(50));
}
