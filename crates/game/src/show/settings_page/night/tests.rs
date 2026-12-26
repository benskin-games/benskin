//! What the page says and which buttons it has.

use super::*;

use crate::theft::night::Repair;

const OFFER: Offer = Offer {
    risk: Risk::High,
    lacks_a_padlock: true,
    sells: Some(Bed::Guarded),
    price: 300,
    can_pay: true,
    hours: 9,
    repair: None,
};
const NIGHT: Morning = Morning {
    robbed: false,
    bill: Bill { owner: 2_500, guard: 0, room: 0, repairs: 0, lent_bike: 0 },
};

fn buttons(tells: Tells) -> [bool; 3] {
    [Says::Back, Says::Pay, Says::Sleep].map(|says| !says.words(tells, Language::Fr).is_empty())
}

#[test]
fn the_player_reads_the_risk_before_the_night() {
    let evening = Tells::Evening(OFFER, false);
    assert_eq!(Says::Risk.words(evening, Language::En), "Theft at night: high risk");
    assert!(Says::Advice.words(evening, Language::En).contains("padlock"));
    assert_eq!(Says::Pay.words(evening, Language::En), "Guard: 300");
    let room = Offer { sells: Some(Bed::Room), price: 500, ..OFFER };
    assert_eq!(Says::Pay.words(Tells::Evening(room, true), Language::Fr), "Chambre\u{a0}: 500");
    assert_eq!(buttons(evening), [true; 3]);
}

#[test]
fn nobody_pays_at_home_and_everybody_may_work_all_night() {
    let home = Offer { risk: Risk::None, lacks_a_padlock: false, sells: None, price: 0, ..OFFER };
    assert_eq!(buttons(Tells::Evening(home, false)), [true, false, true]);
    assert_eq!(buttons(Tells::Evening(OFFER, true)), [true; 3]);
    assert_eq!(Says::Back.words(Tells::Evening(OFFER, true), Language::En), "Work all night");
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
    let all = Bill { owner: 1, guard: 2, repairs: 3, lent_bike: 4, room: 5 };
    let shown = words(all, -50);
    assert_eq!(
        shown,
        "Owner 1 + Guard 2 + Room 5 + Repairs 3 + Lent bike 4 = 15 FCFA\nYou owe 50 FCFA"
    );
    assert_eq!(
        words(Bill { owner: 1, ..Bill::default() }, 50),
        "Owner 1 = 1 FCFA\nYou have 50 FCFA"
    );
}

#[test]
fn the_player_reads_how_well_the_driver_sleeps() {
    let rest = |offer| Says::Rest.words(Tells::Evening(offer, true), Language::En);
    assert!(rest(OFFER).contains("focus will not be full"));
    assert!(rest(Offer { risk: Risk::None, sells: None, ..OFFER }).contains("sleep well"));
    assert!(rest(Offer { sells: Some(Bed::Room), ..OFFER }).contains("room refills"));
    assert!(rest(Offer { hours: 2, ..OFFER }).contains("2 h of sleep"));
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
