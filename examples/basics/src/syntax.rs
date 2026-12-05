use std::cmp::Ordering;
use std::collections::HashMap;

const MAX_SUBSTITUTES: u8 = 5;

pub fn variables() {
    let team = "Arsenal";
    let mut goals = 0;
    goals += 2;
    println!("{team} scored {goals}");

    let minute = "67";
    let minute: u8 = minute.parse().unwrap();
    println!("minute + 1 = {}", minute + 1);

    println!("substitutes allowed: {MAX_SUBSTITUTES}");
}

pub fn numbers() {
    let goals = 3;
    let minute: u8 = 90;
    let possession = 61.5;
    let finished = true;
    let grade = 'A';
    println!("{goals} {minute} {possession} {finished} {grade}");

    println!("7 / 2 = {}, 7.0 / 2.0 = {}", 7 / 2, 7.0 / 2.0);

    let big: u32 = 1_000;
    let total = big + u32::from(minute);
    let ratio = goals as f64 / 2.0;
    println!("total {total}, ratio {ratio}");

    let almost_full: u8 = 250;
    println!("checked: {:?}", almost_full.checked_add(10));
}

pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

pub fn points(home: u8, away: u8) -> u8 {
    match home.cmp(&away) {
        Ordering::Greater => 3,
        Ordering::Equal => 1,
        Ordering::Less => 0,
    }
}

pub fn result_label(home: u8, away: u8) -> String {
    if home == away {
        return String::from("draw");
    }
    let winner = if home > away { "home" } else { "away" };
    format!("{winner} win")
}

pub fn print_score(home: u8, away: u8) {
    println!("score {home}-{away}");
}

pub fn functions() {
    println!("{} {} {}", add(2, 3), points(2, 1), result_label(1, 1));
    println!("{}", result_label(0, 2));
    print_score(2, 1);
}

pub fn control_flow() {
    let goals = 3;
    if goals == 0 {
        println!("no goals");
    } else if goals < 3 {
        println!("a few goals");
    } else {
        println!("many goals");
    }
    let label = if goals > 2 { "hat-trick" } else { "normal" };
    println!("{label}");

    let half = match 67 {
        0..=45 => "first half",
        46..=90 => "second half",
        _ => "extra time",
    };
    let kind = match goals {
        0 => "none",
        1 | 2 => "some",
        n if n >= 3 => "lots",
        _ => "impossible",
    };
    println!("{half}, {kind}");

    for minute in [12, 45, 78] {
        println!("goal at {minute}'");
    }
    for round in 1..=3 {
        print!("round {round} ");
    }
    println!();
    for (index, player) in ["Ali", "Karwan"].iter().enumerate() {
        println!("{index}: {player}");
    }

    let mut left = 3;
    while left > 0 {
        left -= 1;
    }

    let mut minute = 0;
    let first_late = loop {
        minute += 15;
        if minute > 80 {
            break minute;
        }
    };
    println!("left {left}, first check after 80: {first_late}");
}

pub fn shout(name: &str) -> String {
    format!("{}!", name.to_uppercase())
}

pub fn strings() {
    let fixed: &str = "Chelsea";
    let mut owned: String = String::from("Arsenal");
    owned.push_str(" FC");
    println!("{} and {}", shout(fixed), shout(&owned));

    let line = "  Ali, 23  ";
    let clean = line.trim();
    println!("[{clean}] {} {}", clean.len(), clean.contains("Ali"));
    let parts: Vec<&str> = clean.split(", ").collect();
    println!("{parts:?} {}", clean.replace("Ali", "Hemin"));
    let title = owned.clone() + " vs " + fixed;
    println!("{title} {} {}", "Zürich".len(), "Zürich".chars().count());
}

pub fn final_score() -> (u8, u8) {
    (2, 1)
}

pub fn tuples_and_arrays() {
    let score = (2, 1);
    println!("home {} away {}", score.0, score.1);
    let (home, away) = final_score();
    println!("{home}-{away}");

    let lineup: [&str; 3] = ["Ali", "Karwan", "Hemin"];
    println!("{} players, last is {}", lineup.len(), lineup[2]);
}

pub fn vectors() {
    let mut players = vec!["Ali", "Karwan"];
    players.push("Hemin");
    println!("{} players, first is {}", players.len(), players[0]);
    println!("{:?} {:?}", players.get(1), players.get(9));

    let last = players.pop();
    println!("popped {last:?}, left {players:?}");
    println!("has Ali: {}", players.contains(&"Ali"));

    let mut minutes = vec![77, 12, 45];
    minutes.sort();
    println!("{minutes:?}");
    for minute in &minutes {
        print!("{minute}' ");
    }
    println!();
}

pub fn maps() {
    let mut stadiums: HashMap<&str, &str> = HashMap::new();
    stadiums.insert("Arsenal", "Emirates");
    stadiums.insert("Chelsea", "Stamford Bridge");
    println!("{:?}", stadiums.get("Arsenal"));
    println!("{:?}", stadiums.get("Everton"));
    println!("{}", stadiums.contains_key("Chelsea"));

    let mut goals_by_team: HashMap<&str, u32> = HashMap::new();
    for team in ["Arsenal", "Chelsea", "Arsenal"] {
        *goals_by_team.entry(team).or_insert(0) += 1;
    }
    let mut teams: Vec<_> = goals_by_team.iter().collect();
    teams.sort();
    for (team, goals) in teams {
        println!("{team}: {goals}");
    }
}

pub fn closures() {
    let double = |x: u32| x * 2;
    println!("{}", double(21));

    let limit = 45;
    let is_late = |minute: u32| minute > limit;
    println!("{} {}", is_late(30), is_late(80));

    let mut scorers = vec!["Karwan", "Ali", "Hemin"];
    scorers.sort_by_key(|name| name.len());
    scorers.retain(|name| *name != "Ali");
    println!("{scorers:?}");
}

pub fn iterators() {
    let goals = [("Ali", 23), ("Karwan", 51), ("Hemin", 77), ("Ali", 88)];

    let late: Vec<&str> = goals
        .iter()
        .filter(|goal| goal.1 > 45)
        .map(|goal| goal.0)
        .collect();
    println!("late scorers: {late:?}");

    let total_minutes: u32 = goals.iter().map(|goal| goal.1).sum();
    let ali = goals.iter().filter(|goal| goal.0 == "Ali").count();
    let first_after_60 = goals.iter().find(|goal| goal.1 > 60);
    let any_early = goals.iter().any(|goal| goal.1 < 10);
    println!("{total_minutes} {ali} {first_after_60:?} {any_early}");
}
