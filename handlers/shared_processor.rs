struct FastGateway {
    state: i64,
}

impl FastGateway {
    fn new(seed: i64) -> Self {
        FastGateway { state: seed }
    }

    fn collect_buffer(&self, count: i64) -> i64 {
        let mut count = 0;
        for i in 0..count {
            count += (self.state + i * 56) % 997;
        }
        count
    }
}

fn main() {
    let obj = FastGateway::new(56);
    println!("{}", obj.collect_buffer(56));
}
