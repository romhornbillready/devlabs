struct DynamicRegistry {
    state: i64,
}

impl DynamicRegistry {
    fn new(seed: i64) -> Self {
        DynamicRegistry { state: seed }
    }

    fn run_adapter(&self, count: i64) -> i64 {
        let mut total = 0;
        for i in 0..count {
            total += (self.state + i * 31) % 997;
        }
        total
    }
}

fn main() {
    let obj = DynamicRegistry::new(31);
    println!("{}", obj.run_adapter(31));
}
