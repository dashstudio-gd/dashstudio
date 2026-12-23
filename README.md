# DashStudio

Native out-of-client level editor and trigger compiler for Geometry Dash 2.2. Very early WIP.

Planning to provide different simulations, potentially both a packaged sim + a bridge to the game (via Geode mod or something) for more accurate tests.

## Crates

- `crates/dash-core` - Core stuff like level format and other shared things
- `crates/dash-sim` - Physics sim and probably geode bridge
- `crates/dashscript` - DashScript compiler
- `crates/dashstudio` - Desktop editor application

## Disclaimer

DashStudio is an independent project. RobTop Games AB does not sponsor,
endorse, or have any affiliation with DashStudio.

Geometry Dash and its assets belong to their respective owners.
DashStudio does not distribute proprietary Geometry Dash assets. We plan
to load the original textures locally from the user's own installation
of Geometry Dash.

## License

DashStudio is licensed under the [GNU General Public License](LICENSE),
version 3 or later (`GPL-3.0-or-later`).
