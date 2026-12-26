//! What the page says and which buttons it has.

use super::*;

use crate::theft::night::Repair;

const OFFER: Offer =
    Offer { risk: Risk::High, lacks_a_padlock: true, guard: 300, can_pay: true, repair: None };
const NIGHT: Morning =
    Morning { robbed: false, bill: Bill { owner: 2_500, guard: 0, repairs: 0, lent_bike: 0 } };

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
    assert_eq!(buttons(Tells::Morning(4, NIGHT, 0)), [false, false, true]);
}

#[test]
fn only_a_broken_bike_can_be_repaired_in_the_evening() {
    let broken = Offer { repair: Some(Repair { price: 1_100, can_pay: true }), ..OFFER };
    let says = |offer, says: Says| says.words(Tells::Evening(offer, false), Language::En);
    assert_eq!(says(broken, Says::Repair), format!("Repair: {}", number(1_100)));
    assert!(says(broken, Says::Bill).contains("stays broken"));
    assert_eq!((says(OFFER, Says::Repair), says(OFFER, Says::Bill)), Default::default());
}

#[test]
fn the_morning_lists_every_cost_of_the_night() {
    let words = |bill, left| {
        let night = Morning { bill, ..NIGHT };
        Says::Bill.words(Tells::Morning(4, night, left), Language::En).replace('\u{a0}', " ")
    };
    let all = Bill { owner: 1, guard: 2, repairs: 3, lent_bike: 4 };
    let shown = words(all, -50);
    assert_eq!(shown, "Owner 1 + Guard 2 + Repairs 3 + Lent bike 4 = 10 FCFA\nYou owe 50 FCFA");
    assert_eq!(
        words(Bill { owner: 1, ..Bill::default() }, 50),
        "Owner 1 = 1 FCFA\nYou have 50 FCFA"
    );
}

/// Both presses in one frame: the night would take the money before the counter does.
#[test]
fn the_night_waits_for_the_repair() {
    let repair = Some(Repair { price: 1_100, can_pay: true });
    let mut app = App::new();
    app.add_message::<OnControls>()
        .add_message::<EndsTheDay>()
        .add_message::<Order>()
        .insert_resource(Tells::Evening(Offer { repair, ..OFFER }, false))
        .init_resource::<Page>()
        .init_resource::<Repaired>()
        .init_resource::<Controls>()
        .init_resource::<Time<Virtual>>()
        .add_systems(Update, answer);
    let press = |app: &mut App, ask| {
        app.world_mut().write_message(OnControls(Press::Night(ask)));
    };
    let count = |app: &App| {
        let world = app.world();
        (world.resource::<Messages<Order>>().len(), world.resource::<Messages<EndsTheDay>>().len())
    };
    for ask in [NightAsk::Repair, NightAsk::Repair, NightAsk::Sleep] {
        press(&mut app, ask);
    }
    app.update();
    assert_eq!(count(&app), (1, 0));
    press(&mut app, NightAsk::Sleep);
    app.update();
    assert_eq!(count(&app).1, 1);
}
