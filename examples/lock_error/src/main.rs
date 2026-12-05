use std::sync::{Arc, Mutex};
use std::time::Duration;

#[tokio::main]
async fn main() {
    let goals = Arc::new(Mutex::new(0));
    let shared = Arc::clone(&goals);
    let task = tokio::spawn(async move {
        let mut count = shared.lock().unwrap();
        tokio::time::sleep(Duration::from_millis(10)).await;
        *count += 1;
    });
    task.await.unwrap();
    println!("{}", goals.lock().unwrap());
}
