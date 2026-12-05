#[derive(Debug, Clone, PartialEq)]
pub enum Status {
    Scheduled,
    Live { minute: u8 },
    Finished { home: u8, away: u8 },
}

#[derive(Debug, Clone)]
pub struct Match {
    pub home: String,
    pub away: String,
    pub status: Status,
}

impl Match {
    pub fn new(home: &str, away: &str) -> Self {
        Self {
            home: home.to_string(),
            away: away.to_string(),
            status: Status::Scheduled,
        }
    }

    pub fn kick_off(&mut self) {
        self.status = Status::Live { minute: 0 };
    }

    pub fn describe(&self) -> String {
        match &self.status {
            Status::Scheduled => format!("{} vs {}: not started", self.home, self.away),
            Status::Live { minute } => {
                format!("{} vs {}: live, minute {minute}", self.home, self.away)
            }
            Status::Finished { home, away } => {
                format!("{} {home}-{away} {}", self.home, self.away)
            }
        }
    }
}

pub struct Team {
    pub id: u32,
    pub name: String,
    pub coach: Option<String>,
}

pub fn find_team(teams: &[Team], id: u32) -> Option<&Team> {
    teams.iter().find(|team| team.id == id)
}

pub fn options() {
    let teams = vec![
        Team {
            id: 1,
            name: "Arsenal".into(),
            coach: Some("Mikel".into()),
        },
        Team {
            id: 2,
            name: "Chelsea".into(),
            coach: None,
        },
    ];

    match find_team(&teams, 2) {
        Some(team) => println!("found {}", team.name),
        None => println!("no team"),
    }

    if let Some(team) = find_team(&teams, 9) {
        println!("found {}", team.name);
    }

    let coach = find_team(&teams, 2)
        .and_then(|team| team.coach.as_deref())
        .unwrap_or("unknown");
    println!("coach: {coach}");

    let Some(arsenal) = find_team(&teams, 1) else {
        return;
    };
    println!("{} has id {}", arsenal.name, arsenal.id);
}

pub fn matches() {
    let mut game = Match::new("Arsenal", "Chelsea");
    println!("{}", game.describe());
    game.kick_off();
    println!("{}", game.describe());
    game.status = Status::Finished { home: 2, away: 1 };
    println!("{}", game.describe());
    println!("{game:?}");
}

#[derive(Debug)]
pub enum Event {
    Goal { player: String, minute: u8 },
    Card { player: String, red: bool },
    Substitution { off: String, on: String },
    FullTime,
}

pub fn commentary(event: &Event) -> String {
    match event {
        Event::Goal { player, minute } => format!("{minute}' goal by {player}"),
        Event::Card { player, red: true } => format!("red card for {player}"),
        Event::Card { player, red: false } => format!("yellow card for {player}"),
        Event::Substitution { off, on } => format!("{on} comes on for {off}"),
        Event::FullTime => String::from("full time"),
    }
}

pub fn events() {
    let events = vec![
        Event::Goal {
            player: "Ali".into(),
            minute: 23,
        },
        Event::Card {
            player: "Karwan".into(),
            red: false,
        },
        Event::Substitution {
            off: "Ali".into(),
            on: "Hemin".into(),
        },
        Event::Card {
            player: "Rebin".into(),
            red: true,
        },
        Event::FullTime,
    ];
    for event in &events {
        println!("{}", commentary(event));
    }
    let goals = events
        .iter()
        .filter(|event| matches!(event, Event::Goal { .. }))
        .count();
    println!("goals: {goals}");
}
