// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah and Concat contributors

//! Making the database the first-run choice describes, and importing one
//! that already exists - the two things the launch screen's onboarding and
//! Settings' Database row both do, written once so the app cannot disagree
//! with itself about what either involves.
//!
//! Making one is one motion on the window's thread, and that is deliberate:
//! the app's config state is small by the app's own split - the settings,
//! the recents, the templates - and while the handler runs, nothing else
//! can save, so the state cannot change under the move on Windows where an
//! open file will not be renamed. The handler's own clock logs it if a
//! cross-volume copy ever makes the motion a slow one.
//!
//! Importing one points the platform's config at the database that was
//! picked and reads the state back out of it: the settings, the recents,
//! the templates and the fonts reload, the words re-choose, and what the
//! imported database prefers is what the app now has. The look - the
//! theme, the accent, the playhead - is applied by the caller, which holds
//! the window; this holds the studio.
//!
//! The faults of a folder that would not import are said here, in the
//! interface's language, so every place that imports says them the same
//! way; the plain filesystem reasons of making one are wrapped by the
//! caller, which knows the folder that was picked.

use std::path::{Path, PathBuf};

use concat_host::database::{self, ContentType, Fault};

use super::*;

/// What importing a database ended in.
pub enum Imported {
    /// This database is the app's own now: its settings, its recents and
    /// its templates are what the app has.
    InUse(PathBuf),
    /// The folder picked was the database already in use: nothing to do,
    /// nothing lost.
    Already(PathBuf),
}

impl Studio {
    /// Makes the database in `picked` with the content type chosen, moves
    /// the app's state into it, points the platform's config at it, and
    /// carries the studio over: the config directory the studio holds
    /// becomes the database's, so every save from here on lands in the
    /// database with no further word of it. The first-run choice comes down
    /// with it, and the settings remember the choice as well as the
    /// database does, so it is never asked twice.
    ///
    /// Answered with the database's root - so the caller can say where it
    /// went - or the plain filesystem reason it could not be made.
    pub fn make_database(
        &mut self,
        picked: &Path,
        content: ContentType,
    ) -> Result<PathBuf, String> {
        let platform = database::platform()
            .ok_or_else(|| "no platform config directory to hold the pointer".to_owned())?
            .to_path_buf();
        let root = database::create(picked, content)?;
        database::adopt(&root, &platform)?;
        database::write_pointer(&platform, &root)?;
        // The studio's config is the database's from here: the words
        // re-read from it (a locale dropped into the database travels with
        // it), the recents and the templates re-listed, and the next save
        // of anything lands inside.
        self.host.dirs.config = root.join(database::STATE);
        i18n::select(
            self.prefs.locale.as_deref().unwrap_or(i18n::ENGLISH),
            &self.host.dirs,
        );
        self.languages = i18n::languages(&self.host.dirs);
        self.recents = projects::recents(&self.host.dirs.config);
        self.text_presets = presets::all(&self.host.dirs);
        self.saved_templates = templates::list(&self.host.dirs.config);
        self.installed_fonts = presets::installed_fonts(&self.host.dirs);
        self.prefs.content_type = Some(content.as_str().to_owned());
        self.prefs.save(&self.host.dirs);
        self.start.onboarding = Default::default();
        log::info!(
            "database: made at {}, and the app's state moved into it",
            root.display()
        );
        Ok(root)
    }

    /// Imports the database in `picked` - the database itself, or the one
    /// database a parent folder holds; see `database::find`, which is what
    /// makes the picker forgiving - and makes it the app's own: the
    /// platform's config points at it, and the studio reads its state back
    /// as a launch would: settings, recents, templates, fonts, words.
    ///
    /// The database in use offered to itself is [`Imported::Already`]:
    /// nothing to do. Anything else is the fault, said in the interface's
    /// language, and nothing changed.
    pub fn import_database(&mut self, picked: &Path) -> Result<Imported, String> {
        let platform = database::platform()
            .ok_or_else(|| "no platform config directory to hold the pointer".to_owned())?
            .to_path_buf();
        let root = database::find(picked).map_err(|fault| say(&fault))?;
        // The one in use, offered to itself: the finder's answer is the
        // database the studio's config is already inside.
        if database::within(&self.host.dirs.config).is_some_and(|in_use| in_use == root) {
            return Ok(Imported::Already(root));
        }
        let (_, header) = database::open(&root).map_err(|fault| say(&fault))?;
        database::write_pointer(&platform, &root)?;
        self.host.dirs.config = root.join(database::STATE);
        // The state of the imported database is the app's now, read as a
        // launch reads it - a whole other person's settings, not a merge:
        // two settings files averaged is neither person's app.
        self.prefs = Preferences::load(&self.host.dirs);
        i18n::select(
            self.prefs.locale.as_deref().unwrap_or(i18n::ENGLISH),
            &self.host.dirs,
        );
        self.languages = i18n::languages(&self.host.dirs);
        self.recents = projects::recents(&self.host.dirs.config);
        self.text_presets = presets::all(&self.host.dirs);
        self.saved_templates = templates::list(&self.host.dirs.config);
        self.installed_fonts = presets::installed_fonts(&self.host.dirs);
        // The choice the header holds is the truth, and the settings hold
        // it too from the next save: an imported database older than the
        // choice's mirror cannot be asked again because the mirror was
        // there and the header was not.
        self.prefs.content_type = header
            .content
            .clone()
            .or_else(|| self.prefs.content_type.clone());
        self.prefs.save(&self.host.dirs);
        self.start.onboarding = Default::default();
        log::info!(
            "database: {} imported and in use; its settings and its projects are back",
            root.display()
        );
        Ok(Imported::InUse(root))
    }

    /// Where the database the app runs on lives, as a line for Settings'
    /// Database row: the root of the one in use, empty when there is none.
    pub fn database_at(&self) -> PathBuf {
        database::within(&self.host.dirs.config).unwrap_or_default()
    }

    /// What the app makes, as the studio knows it: the database's own
    /// answer when one is in use, and the settings' otherwise - the same
    /// fact the launch screen's first-run choice asks about, read the
    /// same way it is asked.
    pub fn content_type(&self) -> Option<ContentType> {
        database::within(&self.host.dirs.config)
            .and_then(|root| database::content_of(&root))
            .or_else(|| {
                self.prefs
                    .content_type
                    .as_deref()
                    .and_then(ContentType::from_name)
            })
    }
}

/// What a fault of a folder is, in the interface's language: one sentence
/// for each way a folder is not the database it was hoped to be, said the
/// same wherever one is imported.
fn say(fault: &Fault) -> String {
    match fault {
        Fault::NotDatabase(who) => tf("database.notOne", &[who]),
        Fault::Several(who, names) => tf("database.severalThere", &[who, &names.join(", ")]),
        Fault::Newer(schema) => tf("database.fromANewerApp", &[&schema.to_string()]),
        Fault::Read(why) => tf("database.wouldNotRead", &[why]),
    }
}
