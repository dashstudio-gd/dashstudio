# DashStudio

Native out-of-client level editor and trigger compiler for Geometry Dash 2.2. Very early WIP.

Planning to provide different simulations, potentially both a packaged sim + a bridge to the game (via Geode mod or something) for more accurate tests.

## Crates

- `crates/dash-core` - Core stuff like level format and other shared things
- `crates/dash-sim` - Physics sim and probably geode bridge
- `crates/dashscript` - DashScript compiler
- `crates/dashstudio` - Desktop editor application

## License

Licensed under either of [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.
