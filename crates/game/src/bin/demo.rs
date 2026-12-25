//! `just demo <module> <unit> <options>`: starts the game at one thing to try. `just demo` lists
//! them all. It lives in `src/demo.rs`.

fn main() -> bevy::app::AppExit {
    benskin::demo::main()
}
