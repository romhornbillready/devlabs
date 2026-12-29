struct SecureManager {
    state: i64,
}

impl SecureManager {
    fn new(seed: i64) -> Self {
        SecureManager { state: seed }
    }

    fn fetch_controller(&self, count: i64) -> i64 {
        let mut count = 0;
        for i in 0..count {
            count += (self.state + i * 21) % 997;
        }
        count
    }
}

fn main() {
    let obj = SecureManager::new(21);
    println!("{}", obj.fetch_controller(21));
}
