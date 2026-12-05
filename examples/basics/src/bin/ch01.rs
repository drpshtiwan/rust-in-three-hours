use std::collections::HashMap;

fn score(scores: &HashMap<u32, String>, id: u32) -> Option<&String> {
    scores.get(&id)
}

fn main() {
    let scores = HashMap::from([(1, String::from("2-1"))]);
    match score(&scores, 9) {
        Some(text) => println!("{text}"),
        None => println!("no match with that id"),
    }
}
