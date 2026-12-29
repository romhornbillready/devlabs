struct SmartProvider {
    state: i64,
}

impl SmartProvider {
    fn new(seed: i64) -> Self {
        SmartProvider { state: seed }
    }

    fn dispatch_scheduler(&self, count: i64) -> i64 {
        let mut total = 0;
        for i in 0..count {
            total += (self.state + i * 86) % 997;
        }
        total
    }
}

fn main() {
    let obj = SmartProvider::new(86);
    println!("{}", obj.dispatch_scheduler(86));
}
