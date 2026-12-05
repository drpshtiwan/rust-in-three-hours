use basics::errors::total_minutes;

#[test]
fn adds_the_minutes_of_every_goal() {
    assert_eq!(total_minutes(&["Ali, 23", "Karwan, 51"]).unwrap(), 74);
}

#[test]
fn stops_at_the_first_bad_line() {
    let error = total_minutes(&["Ali, 23", "oops"]).unwrap_err();
    assert_eq!(error.to_string(), "no comma in \"oops\"");
}
