# bevy_mesh 0.20.1 with one change

This is `bevy_mesh` 0.20.1 from crates.io. Only `Mesh::write_packed_vertex_buffer_data` in `src/mesh.rs`
differs. The change is marked with `BENSKIN`.

The original writes each attribute of all corners straight into the mapped memory of the graphics chip,
one attribute after the other. On an RTX 4070, 90,000 corners with five attributes take 3.2 ms that way,
and the drawing waits. In one pass, the same bytes take 0.3 ms.

Remove this folder and its line in the root `Cargo.toml` once a release of Bevy writes them in one pass.
