pub fn print_team(name: &str) {
    println!("team: {name}");
}

pub fn add_goal(scorers: &mut Vec<String>, player: &str) {
    scorers.push(player.to_string());
}

pub fn moves_and_borrows() {
    let team = String::from("Arsenal");
    let same = team;
    println!("{same}");

    let minute = 45;
    let copy = minute;
    println!("{minute} {copy}");

    let name = String::from("Chelsea");
    print_team(&name);
    print_team(&name);

    let mut scorers = Vec::new();
    add_goal(&mut scorers, "Ali");
    add_goal(&mut scorers, "Karwan");
    println!("{scorers:?}");
}

pub fn three_fixes() {
    let name = String::from("Liverpool");
    let backup = name.clone();
    let moved = name;
    println!("{backup} {moved}");

    let mut players = vec![String::from("Ali")];
    let first = players[0].clone();
    players.push(String::from("Karwan"));
    println!("{first} {players:?}");

    let mut squad = vec![String::from("Hemin")];
    let count = squad.len();
    squad.push(String::from("Rebin"));
    println!("had {count}, now {}", squad.len());
}

pub fn total(minutes: &[u32]) -> u32 {
    minutes.iter().sum()
}

pub fn add_stoppage_time(minutes: &mut Vec<u32>, extra: u32) {
    for minute in minutes.iter_mut() {
        if *minute > 90 {
            *minute += extra;
        }
    }
    minutes.push(90 + extra);
}

pub fn borrow_in_loops() {
    let mut minutes = vec![12, 45, 91];
    println!("total before: {}", total(&minutes));
    add_stoppage_time(&mut minutes, 3);
    println!("after: {minutes:?}, total {}", total(&minutes));

    let players = vec![String::from("Ali"), String::from("Karwan")];
    for player in &players {
        println!("reading {player}");
    }
    println!("still have {} players", players.len());
    for player in players {
        println!("taking {player}");
    }
}
