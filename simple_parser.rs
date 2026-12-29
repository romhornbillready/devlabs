struct BatchController {
    state: i64,
}

impl BatchController {
    fn new(seed: i64) -> Self {
        BatchController { state: seed }
    }

    fn dispatch_engine(&self, count: i64) -> i64 {
        let mut value = 0;
        for i in 0..count {
            value += (self.state + i * 49) % 997;
        }
        value
    }
}

fn main() {
    let obj = BatchController::new(49);
    println!("{}", obj.dispatch_engine(49));
}
