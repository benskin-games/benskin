//! The memory budget.

use super::*;

#[test]
fn smallest_sizes_count() {
    let mut streams = streams(64 * MB);
    streams.add(A, 512);
    streams.add(B, 512);
    settle(&mut streams, &[], 0.0);
    assert_eq!(streams.memory(), 2 * chain(64));
}

#[test]
fn big_size_counts_with_the_smallest_under_it() {
    let mut streams = ready(64 * MB, 512);
    settle(&mut streams, &[(A, 400.0)], 1.0);
    assert_eq!(streams.memory(), chain(64) + chain(512));
}

#[test]
fn size_on_its_way_counts_from_the_first_file_asked_for() {
    let mut streams = ready(64 * MB, 512);
    streams.see(A, 400.0);
    streams.plan(1.0);
    assert_eq!(streams.memory(), chain(64) + chain(512));
}

#[test]
fn more_useful_texture_gets_the_room() {
    // Room for one texture at 1024 px and one at 512 px, and for one of them to change.
    let room = 2 * chain(64) + chain(1024) + chain(512) + chain(1024);
    let mut streams = streams(room);
    streams.add(A, 2048);
    streams.add(B, 2048);
    settle(&mut streams, &[], 0.0);
    settle(&mut streams, &[(A, 1500.0), (B, 1900.0)], 1.0);
    assert!(streams.shown(B) > streams.shown(A), "{} and {}", streams.shown(A), streams.shown(B));
}

#[test]
fn texture_without_room_keeps_what_it_shows() {
    let mut streams = ready(chain(64) + chain(128), 2048);
    settle(&mut streams, &[(A, 1500.0)], 1.0);
    assert!(streams.shown(A) <= 128, "{}", streams.shown(A));
}

/// Many textures, needs that change at random, files and uploads that are late or
/// fail: whatever happens, the rules below hold in every frame.
#[test]
fn budget_and_order_hold_through_a_random_ride() {
    let budget = 24 * MB;
    let mut streams = streams(budget);
    let count = 67;
    for index in 0..count {
        streams.add(TextureId(index), [512, 1024, 2048][index as usize % 3]);
    }
    let mut seed = 0x2545_f491_4f6c_dd1d_u64;
    let mut random = move |below: u64| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed % below
    };
    let mut in_flight: Vec<(u64, Event)> = Vec::new();
    let mut loaded_files: BTreeSet<(TextureId, u32)> = BTreeSet::new();
    let mut on_chip: BTreeSet<(TextureId, u32)> = BTreeSet::new();
    let mut needs = vec![0.0_f32; count as usize];
    for frame in 0..3000_u64 {
        let now = frame as f64 / 60.0;
        let (due, later): (Vec<_>, Vec<_>) = in_flight.drain(..).partition(|(at, _)| *at <= frame);
        in_flight = later;
        for (_, event) in due {
            match event {
                Event::Loaded { texture, size } => {
                    loaded_files.insert((texture, size));
                }
                Event::Uploaded { texture, size } => {
                    on_chip.insert((texture, size));
                }
                _ => {}
            }
            streams.handle(event, now);
        }
        for (index, need) in needs.iter_mut().enumerate() {
            if random(40) == 0 {
                *need = [5.0, 90.0, 200.0, 450.0, 900.0, 1800.0][random(6) as usize];
            }
            streams.see(TextureId(index as u32), *need);
        }
        for command in streams.plan(now) {
            let at = frame + 1 + random(20);
            let fails = random(15) == 0;
            match command {
                Command::Load { texture, size } => {
                    let event = if fails {
                        Event::LoadFailed { texture, size }
                    } else {
                        loaded(texture, size)
                    };
                    in_flight.push((at, event));
                }
                Command::Forget { texture, size } => {
                    loaded_files.remove(&(texture, size));
                    in_flight.retain(|(_, event)| {
                        !matches!(event, Event::Loaded { texture: t, size: s } | Event::LoadFailed { texture: t, size: s } if (*t, *s) == (texture, size))
                    });
                }
                Command::Upload { texture, size } => {
                    let mut needed = crate::domain::levels::sizes(64, size);
                    assert!(
                        needed.all(|level| loaded_files.contains(&(texture, level))),
                        "frame {frame}: {texture:?} sent at {size} px without all its files"
                    );
                    let event = if fails {
                        Event::UploadFailed { texture, size }
                    } else {
                        uploaded(texture, size)
                    };
                    in_flight.push((at, event));
                }
                Command::Remove { texture } => {
                    in_flight.retain(|(_, event)| {
                        !matches!(event, Event::Uploaded { texture: t, .. } | Event::UploadFailed { texture: t, .. } if *t == texture)
                    });
                }
                Command::Show { texture, size } => {
                    assert!(
                        on_chip.contains(&(texture, size)),
                        "frame {frame}: {texture:?} shown at {size} px before the chip had it"
                    );
                    on_chip.retain(|&(shown, kept)| shown != texture || kept == size || kept == 64);
                }
            }
        }
        assert!(
            streams.memory() <= budget,
            "frame {frame}: {} bytes over {budget}",
            streams.memory()
        );
    }
    let grown = (0..count).filter(|&index| streams.shown(TextureId(index)) > 64).count();
    assert!(grown > 0, "no texture ever grew");
}

/// Any needs that stop changing lead to a rest: the commands end, every texture has
/// the size it was granted, and the budget holds on the way.
#[test]
fn needs_that_stop_changing_always_come_to_rest() {
    let mut seed = 0x9e37_79b9_7f4a_7c15_u64;
    let mut random = move |below: u64| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed % below
    };
    for case in 0..200 {
        let count = 12;
        let budget = [2, 4, 8, 16, 64][random(5) as usize] * MB;
        let mut streams = streams(budget);
        for index in 0..count {
            streams.add(TextureId(index), [512, 1024, 2048][random(3) as usize]);
        }
        for phase in 0..6 {
            let needs: Vec<(TextureId, f32)> = (0..count)
                .map(|index| {
                    let need = [5.0, 90.0, 170.0, 300.0, 450.0, 900.0, 1800.0][random(7) as usize];
                    (TextureId(index), need)
                })
                .collect();
            for round in 0.. {
                for &(texture, pixels) in &needs {
                    streams.see(texture, pixels);
                }
                let commands = streams.plan(0.0);
                assert!(streams.memory() <= budget, "case {case}, phase {phase}: over the budget");
                if commands.is_empty() {
                    break;
                }
                assert!(round < 60, "case {case}, phase {phase}: no rest, {commands:?}");
                for command in commands {
                    match command {
                        Command::Load { texture, size } => {
                            streams.handle(loaded(texture, size), 0.0)
                        }
                        Command::Upload { texture, size } => {
                            streams.handle(uploaded(texture, size), 0.0)
                        }
                        _ => {}
                    }
                }
            }
        }
    }
}
