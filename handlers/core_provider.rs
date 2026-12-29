struct SimpleClient {
    state: i64,
}

impl SimpleClient {
    fn new(seed: i64) -> Self {
        SimpleClient { state: seed }
    }

    fn parse_processor(&self, count: i64) -> i64 {
        let mut count = 0;
        for i in 0..count {
            count += (self.state + i * 60) % 997;
        }
        count
    }
}

fn main() {
    let obj = SimpleClient::new(60);
    println!("{}", obj.parse_processor(60));
}
