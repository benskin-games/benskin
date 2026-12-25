use super::*;

const SOMEWHERE: Voice = Voice::Place(Vec3::ZERO);

fn say(speech: &mut Speech, who: Passenger, moment: Moment) -> bool {
    speech.say(jokes_of(who), moment, SOMEWHERE, Spoken::default())
}

#[test]
fn each_passenger_has_their_own_jokes() {
    let known = Passenger::ALL.into_iter().filter(|who| !who.is_stranger());
    let first: Vec<_> =
        known.map(|who| jokes_of(who).first().map(|joke| joke.versions[0].fr)).collect();
    for (at, joke) in first.iter().enumerate() {
        assert!(joke.is_some() && !first[..at].contains(joke), "{joke:?}");
    }
}

#[test]
fn small_talk_waits_for_a_silence_and_the_rest_does_not() {
    let mut speech = Speech::default();
    assert!(!say(&mut speech, Passenger::Groom, Moment::Bump));
    assert!(say(&mut speech, Passenger::Groom, Moment::Boarding));
    assert!(!say(&mut speech, Passenger::Groom, Moment::Bump));
    speech.pass(6.0);
    assert!(speech.now().is_none());
    assert!(!say(&mut speech, Passenger::Groom, Moment::Bump));
    speech.pass(AFTER_A_BUMP);
    assert!(!say(&mut speech, Passenger::Groom, Moment::Traffic));
    assert!(say(&mut speech, Passenger::Groom, Moment::Bump));
    assert!(say(&mut speech, Passenger::LateStudent, Moment::Paying));
    assert_eq!(speech.now().map(|said| said.moment), Some(Moment::Paying));
}

#[test]
fn a_client_who_comes_back_tells_another_version() {
    let mut speech = Speech::default();
    let lines = [(); 3].map(|()| {
        say(&mut speech, Passenger::Grandfather, Moment::Boarding);
        speech.now().map(|said| said.line.fr)
    });
    assert!(lines[0] != lines[1] && lines[1] != lines[2] && lines[0] != lines[2], "{lines:?}");
}

#[test]
fn a_passenger_without_a_joke_leaves_the_word_to_others() {
    let mut speech = Speech::default();
    assert!(!say(&mut speech, Passenger::Groom, Moment::Paying));
    assert_eq!(speech.now(), None);
}
