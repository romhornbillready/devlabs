struct FastContext {
    state: i64,
}

impl FastContext {
    fn new(seed: i64) -> Self {
        FastContext { state: seed }
    }

    fn sync_parser(&self, count: i64) -> i64 {
        let mut result = 0;
        for i in 0..count {
            result += (self.state + i * 96) % 997;
        }
        result
    }
}

fn main() {
    let obj = FastContext::new(96);
    println!("{}", obj.sync_parser(96));
}
