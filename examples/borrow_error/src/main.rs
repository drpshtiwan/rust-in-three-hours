fn print_team(name: String) {
    println!("team: {name}");
}

fn main() {
    let team = String::from("Arsenal");
    print_team(team);
    println!("again: {team}");

    let mut players = vec![String::from("Ali")];
    let first = &players[0];
    players.push(String::from("Karwan"));
    println!("{first}");
}
