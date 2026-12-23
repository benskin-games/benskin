//! One frame of streaming: take in what the ports finished, ask the rules, and do what they say.

use crate::{
    domain::{
        levels::sizes,
        streams::{Command, Event, Streams},
    },
    ports::{Chip, ChipError, ChipResult, FileBytes, FileResult, Files},
};

/// Runs one frame, and returns what was done. `now` is the time in seconds.
///
/// A file or an upload that fails is told to the rules, which keep the smaller size. Nothing
/// here stops the game.
pub fn step(
    streams: &mut Streams,
    files: &mut impl Files,
    chip: &mut impl Chip,
    now: f64,
) -> Vec<Command> {
    for ended in files.poll() {
        let FileResult { texture, size, result } = ended;
        let event = match result {
            Ok(()) => Event::Loaded { texture, size },
            Err(error) => {
                tracing::warn!(?texture, size, %error, "a texture file did not load");
                Event::LoadFailed { texture, size }
            }
        };
        streams.handle(event, now);
    }
    for ended in chip.poll() {
        let ChipResult { texture, size, result } = ended;
        let event = match result {
            Ok(()) => Event::Uploaded { texture, size },
            Err(error) => {
                tracing::warn!(?texture, size, %error, "a texture did not reach the graphics chip");
                Event::UploadFailed { texture, size }
            }
        };
        streams.handle(event, now);
    }

    let smallest = streams.settings().smallest;
    let commands = streams.plan(now);
    for &command in &commands {
        match command {
            Command::Load { texture, size } => files.request(texture, size),
            Command::Forget { texture, size } => files.forget(texture, size),
            Command::Upload { texture, size } => {
                let mut wanted: Vec<u32> = sizes(smallest, size).collect();
                wanted.reverse();
                let parts: Option<Vec<FileBytes>> =
                    wanted.into_iter().map(|part| files.bytes(texture, part)).collect();
                let begun = match parts {
                    Some(parts) => chip.begin(texture, size, parts),
                    None => Err(ChipError::NotReady { size }),
                };
                if let Err(error) = begun {
                    tracing::warn!(?texture, size, %error, "a texture was not sent to the graphics chip");
                    streams.handle(Event::UploadFailed { texture, size }, now);
                }
            }
            Command::Show { texture, size } => {
                if let Err(error) = chip.show(texture, size) {
                    tracing::error!(?texture, size, %error, "a texture could not be shown");
                }
            }
            Command::Remove { texture } => chip.remove(texture),
        }
    }
    commands
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        domain::{
            levels::{Blocks, sizes},
            streams::{Settings, TextureId},
        },
        memory::{MemoryChip, MemoryFiles},
    };

    const A: TextureId = TextureId(1);
    const B: TextureId = TextureId(2);

    /// Two textures with a file for every size up to 512 px, and no file of 256 px for `B`.
    fn rig() -> (Streams, MemoryFiles, MemoryChip) {
        let mut streams = Streams::new(Settings::default(), Blocks::BC7);
        let mut files = MemoryFiles::default();
        for texture in [A, B] {
            streams.add(texture, 512);
            for size in sizes(64, 512) {
                let bytes = if size == 64 {
                    Blocks::BC7.chain_bytes(64)
                } else {
                    Blocks::BC7.level_bytes(size)
                };
                files.stored.insert((texture, size), vec![size as u8; bytes]);
            }
        }
        files.stored.remove(&(B, 256));
        (streams, files, MemoryChip::new(Blocks::BC7, 64))
    }

    fn ride(rig: &mut (Streams, MemoryFiles, MemoryChip), needs: &[(TextureId, f32)], frames: u32) {
        for frame in 0..frames {
            for &(texture, pixels) in needs {
                rig.0.see(texture, pixels);
            }
            step(&mut rig.0, &mut rig.1, &mut rig.2, f64::from(frame) / 60.0);
        }
    }

    #[test]
    fn far_texture_reaches_the_screen_at_its_smallest_size() {
        let mut rig = rig();
        ride(&mut rig, &[], 10);
        assert_eq!(rig.2.shown(A), Some(64));
    }

    #[test]
    fn close_texture_reaches_the_screen_at_the_size_it_needs() {
        let mut rig = rig();
        ride(&mut rig, &[(A, 400.0)], 20);
        assert_eq!(rig.2.shown(A), Some(512));
    }

    #[test]
    fn texture_is_never_without_a_size_once_it_has_one() {
        let mut rig = rig();
        ride(&mut rig, &[], 10);
        for frame in 0..60 {
            let pixels = if frame < 30 { 400.0 } else { 10.0 };
            ride(&mut rig, &[(A, pixels)], 1);
            assert!(rig.2.shown(A).is_some(), "frame {frame}");
        }
    }

    #[test]
    fn texture_with_a_missing_file_stops_at_the_size_under_it() {
        let mut rig = rig();
        ride(&mut rig, &[(B, 400.0)], 20);
        assert_eq!(rig.2.shown(B), Some(128));
    }

    #[test]
    fn size_with_a_missing_file_is_never_sent_to_the_chip() {
        let mut rig = rig();
        let mut sent = Vec::new();
        for frame in 0..20 {
            rig.0.see(B, 400.0);
            let commands = step(&mut rig.0, &mut rig.1, &mut rig.2, f64::from(frame) / 60.0);
            sent.extend(commands.into_iter().filter_map(|command| match command {
                Command::Upload { texture: B, size } => Some(size),
                _ => None,
            }));
        }
        assert_eq!(sent, [64, 128]);
    }

    #[test]
    fn chip_holds_what_the_rules_count() {
        let mut rig = rig();
        ride(&mut rig, &[(A, 400.0), (B, 400.0)], 20);
        assert_eq!(rig.2.memory(), rig.0.memory());
    }

    #[test]
    fn far_again_texture_gives_its_memory_back() {
        let mut rig = rig();
        ride(&mut rig, &[(A, 400.0)], 20);
        ride(&mut rig, &[], 5);
        assert_eq!(rig.2.memory(), 2 * Blocks::BC7.chain_bytes(64));
    }

    #[test]
    fn file_of_the_wrong_length_stops_at_the_size_under_it() {
        let mut rig = rig();
        rig.1.stored.insert((A, 512), vec![0; 10]);
        ride(&mut rig, &[(A, 400.0)], 20);
        assert_eq!(rig.2.shown(A), Some(256));
    }

    #[test]
    fn files_are_dropped_once_the_chip_has_them() {
        let mut rig = rig();
        ride(&mut rig, &[(A, 400.0)], 20);
        assert_eq!(rig.1.bytes(A, 512), None);
    }
}
