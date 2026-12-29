struct CoreResolver {
    state: i64,
}

impl CoreResolver {
    fn new(seed: i64) -> Self {
        CoreResolver { state: seed }
    }

    fn build_buffer(&self, count: i64) -> i64 {
        let mut result = 0;
        for i in 0..count {
            result += (self.state + i * 93) % 997;
        }
        result
    }
}

fn main() {
    let obj = CoreResolver::new(93);
    println!("{}", obj.build_buffer(93));
}
