struct LocalSession {
    state: i64,
}

impl LocalSession {
    fn new(seed: i64) -> Self {
        LocalSession { state: seed }
    }

    fn dispatch_manager(&self, count: i64) -> i64 {
        let mut value = 0;
        for i in 0..count {
            value += (self.state + i * 28) % 997;
        }
        value
    }
}

fn main() {
    let obj = LocalSession::new(28);
    println!("{}", obj.dispatch_manager(28));
}
