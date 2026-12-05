//! Small snippets from the quick book that are not in the modules.

pub fn largest<T>(items: &[T]) -> Option<T>
where
    T: PartialOrd + Copy,
{
    let mut best = *items.first()?;
    for &item in items {
        if item > best {
            best = item;
        }
    }
    Some(best)
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let url = "sqlite::memory:";
    let pool = sqlx::sqlite::SqlitePoolOptions::new().connect(url).await?;
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    println!("{:?} {}", largest(&[2, 7, 1]), listener.local_addr()?.ip());
    pool.close().await;

    let teams = [("Arsenal", 3), ("Chelsea", 1)];
    let mut goals = vec![("Ali", 51), ("Karwan", 23)];
    goals.sort_by_key(|g| g.1);
    let names = teams.iter().map(|t| t.0).collect::<Vec<_>>();
    let coach: Option<&str> = None;
    println!(
        "{goals:?} {names:?} {}",
        coach.map(|c| c.len()).unwrap_or(0)
    );
    let team = Team {
        name: "Arsenal".into(),
        points: 3,
    };
    println!("{} {}", team.name, team.points);
    Ok(())
}

pub struct Team {
    pub name: String,
    points: u32,
}
