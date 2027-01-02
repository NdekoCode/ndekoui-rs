//! The pictures that items bring into the `public` folder of an app.

use std::borrow::Cow;
use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;

use gpui::{AssetSource, Result, SharedString};

/// Reads the pictures of the items from a folder of the machine.
pub struct PublicFiles {
    folder: PathBuf,
}

impl PublicFiles {
    pub fn new(folder: impl Into<PathBuf>) -> Self {
        let folder = folder.into();
        Self { folder }
    }
}

impl AssetSource for PublicFiles {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        // An item names a picture as the web does: `/images/scenes/scene-01.svg`.
        let name = path.trim_start_matches('/');
        match fs::read(self.folder.join(name)) {
            Ok(bytes) => Ok(Some(Cow::Owned(bytes))),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error.into()),
        }
    }

    fn list(&self, _path: &str) -> Result<Vec<SharedString>> {
        Ok(Vec::new())
    }
}
