use super::*;

/// What this habit earns a day. `price` replaces that of every drink.
fn net(drinks: Drinks, price: Option<i64>) -> i64 {
    let driver = Driver { drinks, ..Rider::ReadsClues.into() };
    let mut tariffs = Tariffs::shipped().unwrap();
    if let Some(price) = price {
        let bar = &mut tariffs.bar;
        (bar.beer, bar.spirit, bar.juice) = (price, price, price);
    }
    average_net(driver, &tariffs, 5_000)
}

#[test]
fn each_stop_at_a_bar_costs_money() {
    let never = net(Drinks::Never, None);
    for drinks in [Drinks::Juice, Drinks::OneBeer, Drinks::Beer, Drinks::Spirit] {
        let net = net(drinks, None);
        assert!(net < never, "{drinks:?} earns {net}, and {never} without it");
    }
}

/// Nope's rule: nothing about alcohol is good for the player.
#[test]
fn alcohol_costs_more_than_a_juice_at_the_same_price() {
    let [juice, beer, spirit] =
        [Drinks::Juice, Drinks::Beer, Drinks::Spirit].map(|drinks| net(drinks, Some(400)));
    assert!(juice > beer && beer > spirit, "juice {juice}, beer {beer}, spirit {spirit}");
}
