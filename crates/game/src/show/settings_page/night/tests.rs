//! What the page says and which buttons it has.

use super::*;

const OFFER: Offer = Offer { risk: Risk::High, lacks_a_padlock: true, guard: 300, can_pay: true };

fn buttons(tells: Tells) -> [bool; 3] {
    [Says::Back, Says::Guard, Says::Sleep].map(|says| !says.words(tells, Language::Fr).is_empty())
}

#[test]
fn the_player_reads_the_risk_before_the_night() {
    let evening = Tells::Evening(OFFER, false);
    assert_eq!(Says::Risk.words(evening, Language::En), "Theft at night: high risk");
    assert!(Says::Advice.words(evening, Language::En).contains("padlock"));
    assert!(Says::Guard.words(evening, Language::En).contains("300"));
    assert_eq!(buttons(evening), [true; 3]);
}

#[test]
fn nobody_needs_a_guard_at_home_and_nobody_goes_on_after_the_end() {
    let home = Offer { risk: Risk::None, lacks_a_padlock: false, ..OFFER };
    assert_eq!(buttons(Tells::Evening(home, false)), [true, false, true]);
    assert_eq!(buttons(Tells::Evening(OFFER, true)), [false, true, true]);
    assert_eq!(buttons(Tells::Morning(4, true)), [false, false, true]);
}
