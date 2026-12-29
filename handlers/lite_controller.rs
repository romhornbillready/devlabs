struct SimpleAdapter {
    state: i64,
}

impl SimpleAdapter {
    fn new(seed: i64) -> Self {
        SimpleAdapter { state: seed }
    }

    fn fetch_service(&self, count: i64) -> i64 {
        let mut acc = 0;
        for i in 0..count {
            acc += (self.state + i * 11) % 997;
        }
        acc
    }
}

fn main() {
    let obj = SimpleAdapter::new(11);
    println!("{}", obj.fetch_service(11));
}
