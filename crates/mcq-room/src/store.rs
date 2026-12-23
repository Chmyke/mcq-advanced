//! The room's folder: one file per copy handed in, and `unfinished/` for the drafts, so a crash
//! or a power cut of the teacher's computer loses nothing a student was told had arrived.

use std::io::Write;
use std::path::{Path, PathBuf};

use crate::{Stage, is_token};

const DRAFTS: &str = "unfinished";
const EXTENSION: &str = "mcqres";

pub(crate) struct Store {
    folder: PathBuf,
}

impl Store {
    pub(crate) fn open(folder: PathBuf) -> std::io::Result<Self> {
        std::fs::create_dir_all(folder.join(DRAFTS))?;
        Ok(Self { folder })
    }

    pub(crate) fn folder(&self) -> &Path {
        &self.folder
    }

    fn path(&self, token: &str, stage: Stage) -> PathBuf {
        let folder = match stage {
            Stage::Draft => self.folder.join(DRAFTS),
            Stage::HandedIn => self.folder.clone(),
        };
        folder.join(format!("{token}.{EXTENSION}"))
    }

    /// Written aside, flushed, then renamed: a file under its final name is always whole.
    pub(crate) fn write(&self, token: &str, stage: Stage, bytes: &[u8]) -> std::io::Result<()> {
        let path = self.path(token, stage);
        let part = path.with_extension("part");
        let mut file = std::fs::File::create(&part)?;
        file.write_all(bytes)?;
        if stage == Stage::HandedIn {
            file.sync_all()?;
        }
        drop(file);
        std::fs::rename(&part, &path)?;
        if stage == Stage::HandedIn {
            // The draft has done its work; one left behind only shows a copy twice on disk.
            let _ = std::fs::remove_file(self.path(token, Stage::Draft));
        }
        Ok(())
    }

    /// The copies a former opening of this room received, handed in ones last so they win.
    pub(crate) fn load(&self) -> Vec<(String, Stage, Vec<u8>)> {
        let mut found = Vec::new();
        for (folder, stage) in [
            (self.folder.join(DRAFTS), Stage::Draft),
            (self.folder.clone(), Stage::HandedIn),
        ] {
            for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
                let path = entry.path();
                let token = path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or_default();
                if path.extension().is_some_and(|e| e == EXTENSION)
                    && is_token(token)
                    && let Ok(bytes) = std::fs::read(&path)
                {
                    found.push((token.to_string(), stage, bytes));
                }
            }
        }
        found
    }
}
