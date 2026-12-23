# DashStudio

Native out-of-client level editor and trigger compiler for Geometry Dash 2.2. Very early WIP.

Planning to provide different simulations, potentially both a packaged sim + a bridge to the game (via Geode mod or something) for more accurate tests.

Will never package real GD assets, we'll require the user to supply their own game installation to use for that.

## Crates

- `crates/dash-core` - Core stuff like level format and other shared things
- `crates/dash-sim` - Physics sim and probably geode bridge
- `crates/dashscript` - DashScript compiler
- `crates/dashstudio` - Desktop editor application

## Disclaimer

DashStudio is an independent, community-developed project and is not
affiliated with, endorsed by, or sponsored by RobTop Games AB.

Geometry Dash and its associated assets are the property of their
respective owners. DashStudio does not distribute any proprietary
Geometry Dash assets.

## License

Licensed under either of [MIT](LICENSE-MIT) or
[Apache-2.0](LICENSE-APACHE), at your option.

Rendering original Geometry Dash assets requires a separately purchased
and installed copy of Geometry Dash. Assets are loaded locally from the
user's installation.
