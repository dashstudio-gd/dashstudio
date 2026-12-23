//! Geometry Dash level export
//!
//! ```
//! let level = dash_core::gd::new_level("Empty");
//! let encoded = dash_core::gd::export(level)?;
//! # Ok::<(), std::io::Error>(())
//! ```

use std::io;

use gdlib::cclocallevels::gdlevel::{
    GDLevel,
    enums::GDLevelType,
    leveldata::{GDLevelData, GDLevelState},
    version::GDVersion,
};

/// Creates a local GD 2.2091 level with `gdlib` defaults
pub fn new_level(name: impl Into<String>) -> GDLevel {
    let mut level = GDLevel::with_level_data(GDVersion::GD22091, GDLevelData::default());
    level.identity.name = name.into();
    level.identity.level_type = GDLevelType::Local;
    level.flags.is_editable = true;
    level
}

/// Encodes an editable level as a `.gdlvl` file
pub fn export(mut level: GDLevel) -> io::Result<String> {
    let count = match &level.content.data {
        Some(GDLevelState::Decrypted(data)) => {
            let count = data.objects.len();
            // GD omits k4 for untouched levels
            if count == 0 && data.headers == GDLevelData::default().headers {
                level.content.data = None;
            }
            count
        }
        None => 0,
        Some(GDLevelState::Encrypted(_)) => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "expected editable level data",
            ));
        }
    };
    level.content.object_count = i32::try_from(count)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "too many objects"))?;
    Ok(level.serialise_to_gdlvl_stripped_keys())
}

#[cfg(test)]
mod tests {
    use super::*;
    use gdlib::cclocallevels::{
        gdlevel::leveldata::{GDLevelHeaderKey::A, GDLevelHeaderValue as Value},
        gdobj::GDObject,
    };
    use gdlib::core::io::decompress;

    fn exported(level: GDLevel) -> GDLevel {
        let bytes = export(level).unwrap();
        let xml = String::from_utf8(decompress(bytes.into_bytes()).unwrap()).unwrap();
        GDLevel::from_plist_string(xml).unwrap()
    }

    #[test]
    fn matches_blank_level_defaults() {
        let reference =
            GDLevel::from_plist_string(include_str!("../tests/fixtures/empty_level.plist"))
                .unwrap();
        let target = exported(new_level("vanilla"));
        assert_eq!(
            target.identity.binary_version,
            reference.identity.binary_version
        );
        assert_eq!(target.identity.level_type, reference.identity.level_type);
        assert!(target.flags.is_editable);
        assert!(target.content.data.is_none());
    }

    #[test]
    fn keeps_custom_settings_without_objects() {
        let mut level = new_level("Dual");
        let data = level.get_decrypted_data_ref().unwrap();
        data.headers.insert(A(8), Value::Bool(true));
        assert!(exported(level).content.data.is_some());
    }

    #[test]
    fn exports_object_count() {
        let mut level = new_level("Spike");
        level.add_object(GDObject::default_from_id(8));
        assert_eq!(exported(level).content.object_count, 1);
    }
}
