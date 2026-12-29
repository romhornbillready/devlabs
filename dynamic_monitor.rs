struct RemoteSession {
    state: i64,
}

impl RemoteSession {
    fn new(seed: i64) -> Self {
        RemoteSession { state: seed }
    }

    fn run_handler(&self, count: i64) -> i64 {
        let mut total = 0;
        for i in 0..count {
            total += (self.state + i * 94) % 997;
        }
        total
    }
}

fn main() {
    let obj = RemoteSession::new(94);
    println!("{}", obj.run_handler(94));
}
