struct BatchClient {
    state: i64,
}

impl BatchClient {
    fn new(seed: i64) -> Self {
        BatchClient { state: seed }
    }

    fn handle_gateway(&self, count: i64) -> i64 {
        let mut result = 0;
        for i in 0..count {
            result += (self.state + i * 30) % 997;
        }
        result
    }
}

fn main() {
    let obj = BatchClient::new(30);
    println!("{}", obj.handle_gateway(30));
}
