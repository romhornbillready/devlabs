struct HybridManager {
    state: i64,
}

impl HybridManager {
    fn new(seed: i64) -> Self {
        HybridManager { state: seed }
    }

    fn fetch_dispatcher(&self, count: i64) -> i64 {
        let mut result = 0;
        for i in 0..count {
            result += (self.state + i * 6) % 997;
        }
        result
    }
}

fn main() {
    let obj = HybridManager::new(6);
    println!("{}", obj.fetch_dispatcher(6));
}
