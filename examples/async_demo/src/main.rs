use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use tokio::sync::mpsc;

async fn fetch_score(team: &str, wait_ms: u64) -> String {
    tokio::time::sleep(Duration::from_millis(wait_ms)).await;
    format!("{team}: 2")
}

#[tokio::main]
async fn main() {
    let started = Instant::now();
    let a = fetch_score("Arsenal", 300).await;
    let b = fetch_score("Chelsea", 300).await;
    println!(
        "one after the other: {a}, {b} in {} ms",
        started.elapsed().as_millis()
    );

    let started = Instant::now();
    let first = tokio::spawn(fetch_score("Arsenal", 300));
    let second = tokio::spawn(fetch_score("Chelsea", 300));
    let a = first.await.unwrap();
    let b = second.await.unwrap();
    println!(
        "at the same time: {a}, {b} in {} ms",
        started.elapsed().as_millis()
    );

    let (sender, mut receiver) = mpsc::channel::<String>(100);
    let worker = tokio::spawn(async move {
        while let Some(alert) = receiver.recv().await {
            println!("worker sends alert: {alert}");
        }
        println!("worker: channel closed, stopping");
    });
    for alert in ["Goal for Arsenal", "Red card", "Full time"] {
        sender.send(alert.to_string()).await.unwrap();
    }
    drop(sender);
    worker.await.unwrap();

    let goals = Arc::new(Mutex::new(0));
    let mut tasks = Vec::new();
    for _ in 0..10 {
        let goals = Arc::clone(&goals);
        tasks.push(tokio::spawn(async move {
            *goals.lock().unwrap() += 1;
        }));
    }
    for task in tasks {
        task.await.unwrap();
    }
    println!("goals counted by 10 tasks: {}", goals.lock().unwrap());
}
