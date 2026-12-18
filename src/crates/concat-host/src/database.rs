// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah and Concat contributors

//! The app's own database: the small state of the app's life on this
//! machine - the settings, the recents list, the templates, the presets,
//! the imported effects and caption styles - in a folder the person
//! chose, rather than wherever the platform puts a config directory.
//!
//! A database is one folder with one file in it that says what it is:
//!
//! ```text
//! <the folder that was chosen>/VidPilot/
//!     database.json      the header: schema, content type, made when
//!     config/            the app's whole config state, by its own names
//! ```
//!
//! `database.json` is the identity. It is what a folder is a database
//! *by*, so it is read before anything else and refused with its reason
//! when it does not read - never guessed around. `config/` holds the
//! state under the names the app already uses (`settings.json`,
//! `recents.json`, `templates/`, ...), so adopting one is moving those
//! files and nothing is translated twice.
//!
//! The platform's config directory holds a pointer to the chosen folder:
//! `database-location.json`, one line of JSON. That file is the whole of
//! what stays behind - everything else moves into the database - so there
//! is no second copy of any setting to drift out of step. A pointer that
//! names a folder that is not there - a drive unplugged, a stick taken
//! out - is a database the app cannot reach, and a launch goes on the
//! platform's own config rather than not at all; the first-run choice
//! then asks again, and importing the database back is how it is found
//! again. What the fallback period wrote in the platform's config stays
//! there, untouched: the database is the truth again the moment it is
//! back, which is the simple rule and the honest one.
//!
//! What is deliberately not moved: the models, the packs, the sounds and
//! the voices of the app's *data* directory. Those services hold the
//! paths they were made with, and moving gigabytes out from under a
//! running window is the kind of risk this codebase does not take
//! (see `AppDirs`). They are caches and downloads the app rebuilds on
//! their own, by the split its own directories already make; a person who
//! wants everything in one folder makes a `portable` folder beside the
//! executable, which has always carried both.
//!
//! Nothing here touches a window or a word in the interface. Faults come
//! back as [`Fault`], and the window says them in the language chosen;
//! the errors of making a database are plain strings, because they are
//! filesystem facts a person reads once.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

/// The folder the app makes inside the one the person chose, and the name
/// the database is known by when one is imported. One word, so a parent
/// folder holding several databases can say which they are.
pub const NAME: &str = "VidPilot";

/// The database's config state, under the name the app's config directory
/// always had: the settings, the recents, the templates, and the rest.
pub const STATE: &str = "config";

/// The database's own file, at its root: the one thing a folder is a
/// database by.
pub const HEADER: &str = "database.json";

/// The pointer, in the platform's config directory, to the database the
/// app runs on: the file that stays behind when the rest moves in.
pub const POINTER: &str = "database-location.json";

/// The schema this build reads and writes. A database with a larger number
/// was made by a newer app and is refused rather than misread; one with a
/// smaller or absent number is this one's to read.
pub const SCHEMA: u32 = 1;

/// What the app makes, as the first-run choice on the launch screen chose.
/// The two roads the owner's studio takes: the chroma-key shorts and the
/// Minecraft clips. Held by name (`as_str`) in the database's header and
/// in the settings until a database holds it; the closed set is this
/// build's, and a name it does not know is `None` - kept, not crashed on,
/// by the callers that read one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContentType {
    /// Green-screen clips in the Shorts shape: very short chroma-key
    /// material, fetched from Drive or another source, made ready to
    /// publish.
    GreenScreen,
    /// The best and funniest moments of the famous Minecraft streamers,
    /// fetched from Twitch and ready to use.
    Minecraft,
}

impl ContentType {
    /// The name as the files keep it: "green-screen", "minecraft".
    pub fn as_str(self) -> &'static str {
        match self {
            ContentType::GreenScreen => "green-screen",
            ContentType::Minecraft => "minecraft",
        }
    }

    /// The type a name stands for; `None` for a name this build does not
    /// know - a newer build's choice, most likely, kept where it was
    /// rather than dropped.
    pub fn from_name(name: &str) -> Option<ContentType> {
        match name {
            "green-screen" => Some(ContentType::GreenScreen),
            "minecraft" => Some(ContentType::Minecraft),
            _ => None,
        }
    }
}

/// The database's own file. Small on purpose: it says what the folder is
/// and nothing about the app's state, which lives in `config/` under the
/// app's own names.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Header {
    /// The schema, as [`SCHEMA`]. Absent reads as this build's: a file
    /// written before the word needed saying is not a fault.
    #[serde(default = "this_schema")]
    pub schema: u32,
    /// What the app makes, as `ContentType::as_str` names it; `None` when
    /// the choice has not been made - a database made first and chosen
    /// later still is one.
    #[serde(default)]
    pub content: Option<String>,
    /// When the database was made, as seconds since the epoch: a fact
    /// about the folder, read for a report and never for a decision.
    #[serde(default)]
    pub created: u64,
    /// The app version that made the database.
    #[serde(default)]
    pub app: String,
}

/// The schema this build writes, for the field's default.
fn this_schema() -> u32 {
    SCHEMA
}

/// Why a folder would not open as a database. The words for these are the
/// window's, in the language chosen; what each variant carries is what
/// those words need to say.
#[derive(Clone, Debug, PartialEq)]
pub enum Fault {
    /// The folder is not a database: nothing in it names one. The path,
    /// as the person picked it.
    NotDatabase(String),
    /// The folder holds several databases and no way to choose between
    /// them: the parent folder, and the names of each database in it.
    Several(String, Vec<String>),
    /// The database was made by a newer app, whose schema number this
    /// build cannot read.
    Newer(u32),
    /// The header would not read: the file could not be opened, or its
    /// words would not parse. The reason, as the filesystem said it.
    Read(String),
}

/// Where a database is made: the `VidPilot` folder inside the one the
/// person picked. The picked folder keeps its own shape for whatever else
/// lives there; the database is one thing in it, by one name.
pub fn root_in(picked: &Path) -> PathBuf {
    picked.join(NAME)
}

/// Whether `folder` is a database: the header file is what makes one, so
/// this is one look and nothing is read. A folder is not parsed to be
/// known - `open` does that, with its reasons when it does not.
pub fn is_database(folder: &Path) -> bool {
    folder.is_dir() && folder.join(HEADER).is_file()
}

/// Makes the database in the folder the person picked, with the content
/// type they chose, and answers with its root: made, empty of state, and
/// ready for [`adopt`] to move the app's into it.
///
/// The picked folder must be a folder. A `VidPilot` already in it that is
/// a database is refused - that one is imported, not made over - and one
/// that is something else is too, by name, so nothing of the person's is
/// written through.
pub fn create(picked: &Path, content: ContentType) -> Result<PathBuf, String> {
    if !picked.is_dir() {
        return Err(format!(
            "could not make a database in {}: it is not a folder",
            picked.display()
        ));
    }
    let root = root_in(picked);
    if root.exists() {
        return Err(if is_database(&root) {
            format!("a database is already in there: {}", root.display())
        } else {
            format!(
                "could not make {}: something of that name is already there",
                root.display()
            )
        });
    }
    std::fs::create_dir_all(root.join(STATE))
        .map_err(|error| format!("could not make {}: {error}", root.display()))?;
    let header = Header {
        schema: SCHEMA,
        content: Some(content.as_str().to_owned()),
        created: now(),
        app: env!("CARGO_PKG_VERSION").to_owned(),
    };
    write(&root.join(HEADER), &header)?;
    Ok(root)
}

/// Opens the database at `root`: read for what it is, checked against what
/// this build knows, and answered with its root and header. The `config/`
/// a database lost is made again - a database is its header, and the
/// state under it is rebuilt by the app the way a fresh install would.
///
/// The folder may be the one picked from a picker rather than the database
/// root itself; [`find`] turns the one into the other first.
pub fn open(root: &Path) -> Result<(PathBuf, Header), Fault> {
    if !is_database(root) {
        return Err(Fault::NotDatabase(root.display().to_string()));
    }
    let header = read_header(root)?;
    let _ = std::fs::create_dir_all(root.join(STATE));
    Ok((root.to_path_buf(), header))
}

/// The database the person pointed at, when what they picked is not one
/// itself: the picked folder, holding exactly one database in it, names
/// that one; holding several, there is no way to choose and the fault
/// says so; holding none, the fault is that the picked folder is not a
/// database.
///
/// This is the import path's front door, and it is what makes importing
/// forgiving: the parent folder of a database works as well as the
/// database, because that is what a person picks half the time.
pub fn find(picked: &Path) -> Result<PathBuf, Fault> {
    if is_database(picked) {
        return Ok(picked.to_path_buf());
    }
    if !picked.is_dir() {
        return Err(Fault::NotDatabase(picked.display().to_string()));
    }
    let there: Vec<PathBuf> = std::fs::read_dir(picked)
        .map(|entries| {
            entries
                .filter_map(|entry| entry.ok())
                .map(|entry| entry.path())
                .filter(|path| is_database(path))
                .collect()
        })
        .unwrap_or_default();
    match there.as_slice() {
        [] => Err(Fault::NotDatabase(picked.display().to_string())),
        [one] => Ok(one.clone()),
        many => Err(Fault::Several(
            picked.display().to_string(),
            many.iter()
                .filter_map(|path| path.file_name())
                .map(|name| name.to_string_lossy().into_owned())
                .collect(),
        )),
    }
}

/// Reads and checks the header of the database at `root`. A schema this
/// build cannot read is [`Fault::Newer`] and nothing else is looked at; a
/// file that will not open or parse is [`Fault::Read`] with the reason.
pub fn read_header(root: &Path) -> Result<Header, Fault> {
    let bytes =
        std::fs::read(root.join(HEADER)).map_err(|error| Fault::Read(format!("{error}")))?;
    let header: Header =
        serde_json::from_slice(&bytes).map_err(|error| Fault::Read(format!("{error}")))?;
    if header.schema > SCHEMA {
        return Err(Fault::Newer(header.schema));
    }
    Ok(header)
}

/// The content type the database at `root` chose, when its header reads
/// and names one this build knows. `None` for any other way - no database
/// there, a fault in the header, a name this build does not know - and
/// the caller decides what that means: the first-run choice asks again.
pub fn content_of(root: &Path) -> Option<ContentType> {
    let name = read_header(root).ok()?.content?;
    ContentType::from_name(&name)
}

/// Moves the app's config state from `from_config` into the database at
/// `root`: each thing the config directory holds, moved under the
/// database's `config/` by its own name. The pointer file stays behind -
/// it is what tells the next launch where the state went - and what a
/// rename will not carry, this filesystem being on another volume, is
/// copied across and then let go of.
///
/// A name already in the database's `config/` is left as the database has
/// it: adoption happens into a database just made, and when it does not,
/// the database's own thing wins over the platform's stale one.
pub fn adopt(root: &Path, from_config: &Path) -> Result<(), String> {
    let into = root.join(STATE);
    std::fs::create_dir_all(&into)
        .map_err(|error| format!("could not make {}: {error}", into.display()))?;
    let entries = std::fs::read_dir(from_config)
        .map_err(|error| format!("could not read {}: {error}", from_config.display()))?;
    for entry in entries.filter_map(|entry| entry.ok()) {
        let from = entry.path();
        if from.file_name().is_some_and(|name| name == POINTER) {
            continue;
        }
        let Some(name) = from.file_name() else {
            continue;
        };
        let to = into.join(name);
        if to.exists() {
            log::info!(
                "database: {} is already in {}; the database's own is kept",
                to.display(),
                root.display()
            );
            continue;
        }
        if let Err(error) = move_entry(&from, &to) {
            log::warn!(
                "database: {} would not move into {}: {error}",
                from.display(),
                to.display()
            );
        }
    }
    Ok(())
}

/// One file or folder from `from` to `to`: a rename when the filesystem
/// allows it - one motion, atomic, the whole way - and a copy that
/// finishes with the source let go of when it does not, which is what a
/// move between volumes is.
fn move_entry(from: &Path, to: &Path) -> Result<(), String> {
    if std::fs::rename(from, to).is_ok() {
        return Ok(());
    }
    if from.is_dir() {
        copy_dir(from, to).map_err(|error| error.to_string())?;
        std::fs::remove_dir_all(from)
            .map_err(|error| format!("could not remove {}: {error}", from.display()))?;
    } else {
        std::fs::copy(from, to)
            .map_err(|error| format!("could not copy {}: {error}", from.display()))?;
        std::fs::remove_file(from)
            .map_err(|error| format!("could not remove {}: {error}", from.display()))?;
    }
    Ok(())
}

/// A folder copied whole, contents included, to `to` - the half of a move
/// that a rename across volumes cannot do.
fn copy_dir(from: &Path, to: &Path) -> Result<(), String> {
    std::fs::create_dir_all(to)
        .map_err(|error| format!("could not make {}: {error}", to.display()))?;
    for entry in std::fs::read_dir(from)
        .map_err(|error| format!("could not read {}: {error}", from.display()))?
        .filter_map(|entry| entry.ok())
    {
        let from = entry.path();
        let to = to.join(entry.file_name());
        if from.is_dir() {
            copy_dir(&from, &to)?;
        } else {
            std::fs::copy(&from, &to)
                .map_err(|error| format!("could not copy {}: {error}", from.display()))?;
        }
    }
    Ok(())
}

/// Writes `bytes` to `path` whole: a new file beside it, then renamed
/// over it - the same one-motion write the app's own small files go
/// through, kept here so the module stands alone. The database's two
/// files are written once and read back the moment after; what the
/// pattern buys them is a crash between the write and the read leaving
/// the old one rather than a cut-short new one.
fn write_whole(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let (Some(dir), Some(name)) = (path.parent(), path.file_name()) else {
        return Err(format!(
            "could not write {}: it names no file",
            path.display()
        ));
    };
    let mut spelled = name.to_os_string();
    spelled.push(format!(".saving.{}", std::process::id()));
    let temporary = dir.join(spelled);
    std::fs::write(&temporary, bytes)
        .map_err(|error| format!("could not write {}: {error}", temporary.display()))?;
    match std::fs::rename(&temporary, path) {
        Ok(()) => Ok(()),
        Err(error) => {
            let _ = std::fs::remove_file(&temporary);
            Err(format!("could not replace {}: {error}", path.display()))
        }
    }
}

/// Writes the pointer in the platform's config directory: the database
/// the app runs on, as one line of JSON. Written the moment a database is
/// made or imported, and the only thing of the app's state that stays in
/// the platform's config when one has been adopted.
pub fn write_pointer(platform: &Path, root: &Path) -> Result<(), String> {
    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    struct Pointer {
        path: String,
    }
    let pointer = Pointer {
        path: root.to_string_lossy().into_owned(),
    };
    let bytes =
        serde_json::to_vec(&pointer).map_err(|error| format!("could not encode it: {error}"))?;
    write_whole(&platform.join(POINTER), &bytes)
}

/// The database the platform's config points at, when the pointer is there
/// and reads. `None` for anything else - no pointer, words that do not
/// parse, a folder that is not a database - and a launch that answers
/// `None` goes on the platform's own config rather than not at all.
pub fn read_pointer(platform: &Path) -> Option<PathBuf> {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Pointer {
        path: String,
    }
    let bytes = std::fs::read(platform.join(POINTER)).ok()?;
    let pointer: Pointer = serde_json::from_slice(&bytes).ok()?;
    let path = PathBuf::from(pointer.path);
    if path.as_os_str().is_empty() {
        return None;
    }
    Some(path)
}

/// The database the platform's config points at, held to what it must be:
/// the pointer reads, and the folder it names is a database.
///
/// Anything else - a stale pointer, a drive gone - is `None`, and the
/// caller says so once rather than this saying it four ways.
pub fn active(platform: &Path) -> Option<PathBuf> {
    let root = read_pointer(platform)?;
    if !is_database(&root) {
        log::warn!(
            "database: {} is pointed at and is not there as a database; this launch goes on the platform's own config",
            root.display()
        );
        return None;
    }
    Some(root)
}

/// The database `config` is inside, when it is one: the root whose
/// `config/` this is. This is how the running app knows a database holds
/// its state, wherever the platform's config ended up pointing.
pub fn within(config: &Path) -> Option<PathBuf> {
    let root = config.parent()?;
    is_database(root).then(|| root.to_path_buf())
}

/// The platform's config directory as this process started on it, before
/// any database took its place: the home of the pointer, and what the app
/// falls back on. Set once by [`started_on`] on `AppDirs::locate`'s way
/// past - the one moment the platform's config is still what the app has.
static PLATFORM: OnceLock<PathBuf> = OnceLock::new();

/// Records the platform's config directory this process started on; see
/// [`PLATFORM`]. The first word wins, as a process starts on one machine.
pub fn started_on(config: &Path) {
    let _ = PLATFORM.set(config.to_path_buf());
}

/// The platform's config directory this process started on, when it
/// started on one. Where the pointer is written when a database is made
/// or imported; `None` in a process that never located its directories -
/// a test's `AppDirs::under` - and the window says so rather than writes
/// to a guess. A portable build is none too, on purpose: the portable
/// folder is the database.
pub fn platform() -> Option<&'static Path> {
    PLATFORM.get().map(|held| held.as_path())
}

/// Seconds since the epoch, as the header's `created` keeps them. A
/// clock the platform has not set answers zero, which is a true-enough
/// "when" for a database made at that moment.
fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|since| since.as_secs())
        .unwrap_or(0)
}

/// Writes the header, whole, by [`write_whole]'s one motion.
fn write(header_at: &Path, header: &Header) -> Result<(), String> {
    let bytes =
        serde_json::to_vec(header).map_err(|error| format!("could not encode it: {error}"))?;
    write_whole(header_at, &bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A scratch folder for one test, removed on the way out.
    fn scratch(name: &str) -> PathBuf {
        let root =
            std::env::temp_dir().join(format!("concat-database-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        root
    }

    /// Both content types round-trip by name; a name this build does not
    /// know is None, and an empty name is not one either.
    #[test]
    fn content_types_round_trip() {
        for one in [ContentType::GreenScreen, ContentType::Minecraft] {
            assert_eq!(ContentType::from_name(one.as_str()), Some(one));
        }
        assert_eq!(ContentType::from_name("vlogs"), None);
        assert_eq!(ContentType::from_name(""), None);
    }

    /// Making a database makes the folder, the header and the config
    /// directory, and the header says what was chosen and which app made
    /// it. Making one where one already is, or over something else of the
    /// name, is refused.
    #[test]
    fn a_database_is_made_and_not_made_over() {
        let root = scratch("create");
        let made = create(&root, ContentType::Minecraft).unwrap();
        assert_eq!(made, root.join(NAME));
        assert!(made.join(STATE).is_dir());
        let header = read_header(&made).unwrap();
        assert_eq!(header.content.as_deref(), Some("minecraft"));
        assert_eq!(header.schema, SCHEMA);
        assert_eq!(header.app, env!("CARGO_PKG_VERSION"));
        assert!(header.created > 0, "the header says when it was made");

        // Over the database that is already there: refused, and the
        // existing header untouched.
        assert!(create(&root, ContentType::GreenScreen).is_err());
        assert_eq!(
            read_header(&made).unwrap().content.as_deref(),
            Some("minecraft")
        );

        // Over a folder of the name that is not a database: refused too.
        let other = scratch("create-other");
        std::fs::create_dir_all(other.join(NAME)).unwrap();
        assert!(create(&other, ContentType::GreenScreen).is_err());

        // A path that is not a folder at all.
        let file = root.join("a-file");
        std::fs::write(&file, b"not a folder").unwrap();
        assert!(create(&file, ContentType::GreenScreen).is_err());
        let _ = std::fs::remove_dir_all(&root);
        let _ = std::fs::remove_dir_all(&other);
    }

    /// Finding a database takes the database itself, the one database in
    /// a parent folder, and nothing else: a folder with none, a folder
    /// with several, and something that is not a folder are each said.
    #[test]
    fn finding_is_forgiving_up_to_one() {
        let root = scratch("find");
        let first = root.join("backups");
        std::fs::create_dir_all(&first).unwrap();
        let made = create(&first, ContentType::GreenScreen).unwrap();

        // The database itself, and its parent folder naming it.
        assert_eq!(find(&made).unwrap(), made);
        assert_eq!(find(&first).unwrap(), made);

        // A parent folder with no database in it.
        let empty = root.join("empty");
        std::fs::create_dir_all(&empty).unwrap();
        assert!(matches!(find(&empty), Err(Fault::NotDatabase(_))));

        // A folder with two databases directly in it: said, with names.
        // The two are made where the finder sees them - as its own direct
        // children - so the header alone stands for each of them.
        let (one, two) = (root.join("one"), root.join("two"));
        for db in [&one, &two] {
            std::fs::create_dir_all(db).unwrap();
            std::fs::write(db.join(HEADER), br#"{"schema":1}"#).unwrap();
        }
        let fault = find(&root).unwrap_err();
        let Fault::Several(who, names) = fault else {
            panic!("two databases are said as Several, not {fault:?}");
        };
        assert_eq!(who, root.display().to_string());
        assert_eq!(names, ["one".to_owned(), "two".to_owned()]);

        // Something that is not a folder.
        let file = root.join("a-file");
        std::fs::write(&file, b"not a folder").unwrap();
        assert!(matches!(find(&file), Err(Fault::NotDatabase(_))));
        assert!(matches!(
            find(&root.join("no-such-folder")),
            Err(Fault::NotDatabase(_))
        ));
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A header this build cannot read is refused as newer and not read
    /// past; one whose words do not parse is refused with the reason.
    #[test]
    fn a_newer_or_unreadable_header_is_refused() {
        let root = scratch("header");
        let made = create(&root, ContentType::GreenScreen).unwrap();

        let newer = Header {
            schema: SCHEMA + 1,
            content: Some("minecraft".into()),
            created: 0,
            app: "a later build".into(),
        };
        let bytes = serde_json::to_vec(&newer).unwrap();
        std::fs::write(made.join(HEADER), bytes).unwrap();
        assert!(matches!(read_header(&made), Err(Fault::Newer(number)) if number == SCHEMA + 1));

        std::fs::write(made.join(HEADER), b"{not json").unwrap();
        assert!(matches!(read_header(&made), Err(Fault::Read(_))));

        // A header with nothing but a schema this build knows - the shape
        // a hand-made one takes - reads with the rest defaulted.
        std::fs::write(made.join(HEADER), br#"{"schema":1}"#).unwrap();
        let header = read_header(&made).unwrap();
        assert_eq!(header.content, None);
        assert_eq!(header.app, "");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Opening a database reads its header and re-makes a lost `config/`;
    /// a database that is only a header is still one. `content_of` takes
    /// the choice out of the header, and is `None` when there is no
    /// database or no choice.
    #[test]
    fn opening_heals_and_reads_the_choice() {
        let root = scratch("open");
        let made = create(&root, ContentType::Minecraft).unwrap();

        // The config directory gone: made again by opening.
        std::fs::remove_dir_all(made.join(STATE)).unwrap();
        let (opened, header) = open(&made).unwrap();
        assert_eq!(opened, made);
        assert!(made.join(STATE).is_dir());
        assert_eq!(header.content.as_deref(), Some("minecraft"));

        assert_eq!(content_of(&made), Some(ContentType::Minecraft));

        // No database there, no choice to read.
        let empty = root.join("empty");
        std::fs::create_dir_all(&empty).unwrap();
        assert_eq!(content_of(&empty), None);

        // A database whose header holds a name this build does not know:
        // still a database, the choice unknown.
        std::fs::write(made.join(HEADER), br#"{"schema":1,"contentType":"vlogs"}"#).unwrap();
        assert_eq!(content_of(&made), None);
        assert!(open(&made).is_ok());
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Adoption moves the config state into the database and leaves only
    /// the pointer behind: the settings, the recents, the template
    /// library and a folder of the person's own all land under the
    /// database's `config/` by their own names.
    #[test]
    fn adoption_moves_the_state_and_leaves_the_pointer() {
        let root = scratch("adopt");
        let platform = root.join("platform-config");
        std::fs::create_dir_all(platform.join("templates")).unwrap();
        std::fs::write(platform.join("settings.json"), b"{}").unwrap();
        std::fs::write(platform.join("recents.json"), b"[]").unwrap();
        std::fs::write(
            platform.join("templates").join("mine.concat-template"),
            b"pack",
        )
        .unwrap();

        std::fs::create_dir_all(root.join("mine")).unwrap();
        let made = create(&root.join("mine"), ContentType::GreenScreen).unwrap();
        adopt(&made, &platform).unwrap();

        let into = made.join(STATE);
        assert!(into.join("settings.json").is_file());
        assert!(into.join("recents.json").is_file());
        assert!(
            into.join("templates")
                .join("mine.concat-template")
                .is_file()
        );
        assert!(!platform.join("settings.json").exists());
        assert!(!platform.join("templates").exists());

        // The pointer is written after the move, and stays behind.
        write_pointer(&platform, &made).unwrap();
        let left: Vec<_> = std::fs::read_dir(&platform)
            .unwrap()
            .filter_map(|entry| entry.ok())
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(left, [POINTER.to_owned()]);

        // A name already in the database's config is the database's: the
        // platform's stale one is kept where it was.
        let _ = std::fs::write(platform.join("settings.json"), b"stale");
        adopt(&made, &platform).unwrap();
        let kept = std::fs::read(into.join("settings.json")).unwrap();
        assert_eq!(kept, b"{}");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The pointer round-trips and holds to what it must name: a database
    /// that is there. `active` - what a launch asks - takes the one the
    /// pointer names, is `None` for a folder that is not one, and `None`
    /// for words that do not parse.
    #[test]
    fn the_pointer_names_a_database_or_names_nothing() {
        let root = scratch("pointer");
        let platform = root.join("platform-config");
        std::fs::create_dir_all(&platform).unwrap();
        assert_eq!(read_pointer(&platform), None);
        assert_eq!(active(&platform), None);

        std::fs::create_dir_all(root.join("mine")).unwrap();
        let made = create(&root.join("mine"), ContentType::GreenScreen).unwrap();
        write_pointer(&platform, &made).unwrap();
        assert_eq!(read_pointer(&platform), Some(made.clone()));
        assert_eq!(active(&platform), Some(made.clone()));

        // A pointer naming a folder that is not a database: no database.
        std::fs::create_dir_all(root.join("not-one")).unwrap();
        write_pointer(&platform, &root.join("not-one")).unwrap();
        assert_eq!(read_pointer(&platform), Some(root.join("not-one")));
        assert_eq!(active(&platform), None);

        // Words that do not parse: no database.
        std::fs::write(platform.join(POINTER), b"{not json").unwrap();
        assert_eq!(read_pointer(&platform), None);
        assert_eq!(active(&platform), None);

        // An empty path names nothing.
        std::fs::write(platform.join(POINTER), br#"{"path":""}"#).unwrap();
        assert_eq!(read_pointer(&platform), None);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The whole first-run flow, as it happens to the directories: a
    /// platform config with the app's state in it, a database made and
    /// adopted, the pointer written - and the next launch's two
    /// questions, `active` and `within`, answer the database and no
    /// confusion about where the state is.
    #[test]
    fn a_database_is_made_adopted_and_found_again() {
        let root = scratch("flow");
        let platform = root.join("platform-config");
        std::fs::create_dir_all(&platform).unwrap();
        std::fs::write(platform.join("settings.json"), br#"{"dark":false}"#).unwrap();

        std::fs::create_dir_all(root.join("mine")).unwrap();
        let made = create(&root.join("mine"), ContentType::Minecraft).unwrap();
        adopt(&made, &platform).unwrap();
        write_pointer(&platform, &made).unwrap();

        // What a launch finds: the database, and the state inside it.
        assert_eq!(active(&platform), Some(made.clone()));
        assert_eq!(within(&made.join(STATE)), Some(made.clone()));
        assert!(made.join(STATE).join("settings.json").is_file());

        // The config the platform kept is the pointer, and only that.
        let kept: Vec<_> = std::fs::read_dir(&platform)
            .unwrap()
            .filter_map(|entry| entry.ok())
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(kept, [POINTER.to_owned()]);

        // The database gone - the stick taken out - a launch has none and
        // goes on the platform's own config.
        let gone = root.join("gone");
        std::fs::rename(&made, &gone).unwrap();
        assert_eq!(active(&platform), None);
        std::fs::remove_dir_all(&gone).unwrap();
        assert_eq!(active(&platform), None);
        let _ = std::fs::remove_dir_all(&root);
    }
}
