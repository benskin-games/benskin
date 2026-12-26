use super::*;

#[test]
fn a_goat_walks_across_the_street_and_runs_when_bumped() {
    assert_eq!(Model::Goat.movement(1.2).map(|it| it.0), Some("walk"));
    assert_eq!(Model::Goat.movement(6.0).map(|it| it.0), Some("run"));
}

#[test]
fn those_who_stand_look_around_or_peck_and_the_pusher_stops_in_his_step() {
    assert_eq!(Model::Zebu.movement(0.0), Some(("idle", 1.0)));
    assert_eq!(Model::Hen.movement(0.0), Some(("peck", 1.0)));
    assert_eq!(Model::Pusher.movement(0.0), Some(("push", 0.0)));
}

#[test]
fn a_movement_plays_faster_for_someone_who_goes_faster() {
    let pace = |speed| Model::Zebu.movement(speed).map_or(0.0, |it| it.1);
    assert!((pace(1.25 * ZEBU) - 1.0).abs() < 1e-6 && pace(1.5) > pace(1.0));
}

#[test]
fn the_bones_of_the_hidden_rest_after_a_first_movement_until_someone_sees_them() {
    let mut app = App::new();
    let ready = Ready {
        file: AssetId::default(),
        scene: Handle::default(),
        graph: Handle::default(),
        movements: HashMap::from([("idle", AnimationNodeIndex::new(1))]),
    };
    let mut models = Models::default();
    models.ready.insert(Model::Zebu, ready);
    app.insert_resource(models).add_systems(Update, step);
    let world = app.world_mut();
    let graph = AnimationGraphHandle(Handle::default());
    let bones = world.spawn((AnimationPlayer::default(), AnimationTransitions::new(), graph)).id();
    let body = world.spawn(Going::default()).id();
    let shown = Shown { player: Some(bones), ..default() };
    let look = world.spawn((ChildOf(body), Model::Zebu, shown)).id();
    let mut moves_when = |is_seen: bool| {
        let visible =
            if is_seen { InheritedVisibility::VISIBLE } else { InheritedVisibility::HIDDEN };
        app.world_mut().entity_mut(look).insert(visible);
        app.update();
        app.world().entity(bones).contains::<AnimationGraphHandle>()
    };
    assert!(moves_when(false), "the first movement gives them a pose");
    assert!(!moves_when(false));
    assert!(moves_when(true));
    assert!(!moves_when(false));
}
