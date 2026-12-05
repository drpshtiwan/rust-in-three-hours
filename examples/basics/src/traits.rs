use std::fmt;

use crate::data::{Match, Team};

pub trait Describe {
    fn describe(&self) -> String;

    fn headline(&self) -> String {
        self.describe().to_uppercase()
    }
}

impl Describe for Match {
    fn describe(&self) -> String {
        Match::describe(self)
    }
}

impl Describe for Team {
    fn describe(&self) -> String {
        format!("team {} (#{})", self.name, self.id)
    }
}

pub fn print_all<T: Describe>(items: &[T]) {
    for item in items {
        println!("- {}", item.describe());
    }
}

pub fn shout(item: &impl Describe) -> String {
    item.headline()
}

impl fmt::Display for Team {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.name)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct Score {
    pub home: u8,
    pub away: u8,
}

pub fn largest<T: PartialOrd + Copy>(items: &[T]) -> Option<T> {
    let mut best = *items.first()?;
    for &item in items {
        if item > best {
            best = item;
        }
    }
    Some(best)
}

pub fn show() {
    let matches = vec![
        Match::new("Arsenal", "Chelsea"),
        Match::new("Liverpool", "Everton"),
    ];
    print_all(&matches);

    let team = Team {
        id: 7,
        name: "Everton".into(),
        coach: None,
    };
    println!("{}", shout(&team));
    println!("Display: {team}");

    let mixed: Vec<Box<dyn Describe>> =
        vec![Box::new(team), Box::new(matches[0].clone())];
    for item in &mixed {
        println!("* {}", item.describe());
    }

    let score = Score::default();
    let copy = score;
    println!("{score:?} {copy:?} equal: {}", score == copy);
    println!("{:?}", largest(&[3, 9, 4]));
    println!(
        "{:?}",
        largest(&[Score { home: 1, away: 0 }, Score { home: 2, away: 2 }])
    );
}
