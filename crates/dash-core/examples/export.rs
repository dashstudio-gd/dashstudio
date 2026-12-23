//! Just some basic exports for smoke-testing

use std::{env, fs, io};

use dash_core::gd;
use gdlib::cclocallevels::gdobj::{GDObject, meta::GDObjConfig};

fn main() -> io::Result<()> {
    let (level, path) = match env::args().nth(1).as_deref() {
        None => (gd::new_level("Empty"), "empty.gdlvl"),
        Some("spike") => {
            let mut level = gd::new_level("Spike Test");
            let config = GDObjConfig::new().with_pos(315.0, 15.0);
            level.add_object(GDObject::new(8, &config, vec![]));
            (level, "spike.gdlvl")
        }
        Some(_) => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "expected 'spike' or no argument",
            ));
        }
    };

    fs::write(path, gd::export(level)?)?;
    println!("Wrote {path}");
    Ok(())
}
