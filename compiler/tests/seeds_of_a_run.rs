mod numbers_of_a_run;

use numbers_of_a_run::{programs_in, seeds_in};

#[test]
fn a_run_without_variables_keeps_its_seeds_and_a_hundred_programs() {
    assert_eq!(seeds_in(None, 1..=1), Ok(1..=1));
    assert_eq!(seeds_in(None, 1..=3), Ok(1..=3));
    assert_eq!(programs_in(None), Ok(100));
}

#[test]
fn a_range_of_seeds_has_both_ends() {
    let several = seeds_in(Some("301-303"), 1..=1).expect("a range");
    assert_eq!(Vec::from_iter(several), [301, 302, 303]);
    let one = seeds_in(Some("7-7"), 1..=3).expect("a range");
    assert_eq!(Vec::from_iter(one), [7]);
}

#[test]
fn a_number_of_programs_takes_the_place_of_a_hundred() {
    assert_eq!(programs_in(Some("400")), Ok(400));
    assert_eq!(programs_in(Some("1")), Ok(1));
}

#[test]
fn a_wrong_range_of_seeds_is_refused_and_named() {
    for range in [
        "",
        "5",
        "9-3",
        "0-3",
        "a-b",
        "1-",
        "-3",
        "1-3-5",
        "+1-3",
        "01-3",
        " 1-3",
        "1-4294967296",
    ] {
        let problem = format!("OTK0_SEEDS is no range of seeds like 301-320: `{range}`");
        assert_eq!(seeds_in(Some(range), 1..=1), Err(problem));
    }
}

#[test]
fn a_wrong_number_of_programs_is_refused_and_named() {
    for number in ["", "0", "-1", "1.5", "seven", "+5", "0400", "1-3"] {
        let problem = format!("OTK0_PROGRAMS is no number of programs like 400: `{number}`");
        assert_eq!(programs_in(Some(number)), Err(problem));
    }
}
