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
    assert!((pace(1.35 * ZEBU) - 1.0).abs() < 1e-6 && pace(1.5) > pace(1.0));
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

#[test]
fn whoever_was_not_in_the_last_picture_rests_but_a_copy_in_the_water_moves_them() {
    let mut world = World::new();
    let skin = world.spawn(ViewVisibility::HIDDEN).id();
    let is_shown = |world: &mut World| {
        let mut state = bevy::ecs::system::SystemState::<stepping::Pictures>::new(world);
        state.get(world).unwrap().show(&[skin])
    };
    assert!(is_shown(&mut world), "nobody looks yet");
    world.spawn(Camera3d::default());
    assert!(!is_shown(&mut world));
    world.spawn((ViewVisibility::VISIBLE, ChildOf(skin)));
    assert!(is_shown(&mut world));
}

#[test]
fn the_bones_of_whoever_rests_forget_who_moves_them_but_what_they_hold_does_not() {
    use bevy::animation::AnimatedBy;
    let mut app = App::new();
    let movements = HashMap::from([("idle", AnimationNodeIndex::new(1))]);
    let ready = Ready {
        file: AssetId::default(),
        scene: Handle::default(),
        graph: Handle::default(),
        movements,
    };
    let mut models = Models::default();
    models.ready.insert(Model::Zebu, ready);
    app.insert_resource(models).add_systems(Update, step);
    let world = app.world_mut();
    let graph = AnimationGraphHandle(Handle::default());
    let bones = world.spawn((AnimationPlayer::default(), AnimationTransitions::new(), graph)).id();
    let hand = world.spawn((ChildOf(bones), AnimatedBy(bones))).id();
    let other = world.spawn_empty().id();
    let held = world.spawn((ChildOf(hand), AnimatedBy(other))).id();
    let body = world.spawn(Going::default()).id();
    let shown = Shown { player: Some(bones), ..default() };
    let look = world.spawn((ChildOf(body), Model::Zebu, shown)).id();
    let mut moved_when = |visible: InheritedVisibility| {
        app.world_mut().entity_mut(look).insert(visible);
        app.update();
        [hand, held].map(|it| app.world().get::<AnimatedBy>(it).map(|it| it.0))
    };
    assert_eq!(moved_when(InheritedVisibility::VISIBLE), [Some(bones), Some(other)]);
    assert_eq!(moved_when(InheritedVisibility::HIDDEN), [None, Some(other)]);
    assert_eq!(moved_when(InheritedVisibility::VISIBLE), [Some(bones), Some(other)]);
}
