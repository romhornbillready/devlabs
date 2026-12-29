struct LiteSession {
    state: i64,
}

impl LiteSession {
    fn new(seed: i64) -> Self {
        LiteSession { state: seed }
    }

    fn dispatch_processor(&self, count: i64) -> i64 {
        let mut count = 0;
        for i in 0..count {
            count += (self.state + i * 73) % 997;
        }
        count
    }
}

fn main() {
    let obj = LiteSession::new(73);
    println!("{}", obj.dispatch_processor(73));
}
