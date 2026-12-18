// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah and Concat contributors

//! The launch screen's sheet: a new project's name, place, shape, size
//! and rate, the verb that opens one that already exists, the project
//! grid's own two verbs - and the person's channels, the row of them
//! under the greeting, the sheet of the one that was clicked, and the
//! press of Generate that turns a clip of its pool into a video.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use concat_host::automate;
use concat_host::channel::{self, Channel};
use concat_host::database::{self, ContentType};
use concat_host::projects;
use concat_host::sources;

use crate::host::{on_ui, spawn_long};
use crate::i18n::{t, tf};
use crate::platform;
use crate::studio::{
    ASPECTS, RATES, SIZES, Studio, custom_frame, custom_rate, fps_of, frame_size, home_folder,
};
use crate::ui::{
    ChannelAddData, ChannelData, ChannelSheetData, OnboardingData, SourceRowData, StartData,
};

/// Everything that can happen to the launch screen's sheet.
#[derive(Clone, Debug)]
pub enum StartMsg {
    /// Put up the sheet a new project is described on.
    Compose,
    /// Take it down, keeping what was typed for next time.
    Dismiss,
    NameEdited(String),
    LocationEdited(String),
    /// The frame's shape: 16:9, 9:16, 1:1, 4:3.
    AspectChanged(i32),
    /// The frame's size, as the short edge: 720p, 1080p, 4K.
    SizeChanged(i32),
    RateChanged(i32),
    /// The custom frame's sides and rate, as typed.
    CustomWidth(f32),
    CustomHeight(f32),
    CustomFps(f32),
    /// What shows where no picture covers the frame, `[r, g, b, a]`.
    CanvasChanged([u8; 4]),
    DismissError,
    /// Pick where the project folder goes.
    Browse,
    /// The folder the picker answered with.
    FolderChosen(String),
    Create,
    /// Open a project that already exists, picked from disk.
    Open,
    /// The folder the Open picker answered with.
    OpenChosen(PathBuf),
    /// Make a project of a CapCut draft, picked from CapCut's drafts.
    ImportCapcut,
    /// The folder Import was answered with.
    CapcutChosen(PathBuf),
    OpenRecent(String),
    ForgetRecent(String),
    /// Show a project's folder in the file manager.
    RevealRecent(String),
    /// What the projects' search field holds now.
    SearchEdited(String),
    /// How the projects are ordered: [`SORT_RECENT`] or [`SORT_NAME`].
    Sort(i32),
    /// One of the learn-and-community cards, or the version line, by the
    /// name [`link`] knows it by.
    Link(String),
    /// Files or folders dropped on the launch screen: a project folder
    /// opens, and anything else starts a new project to go into.
    Dropped(Vec<PathBuf>),
    /// The first-run choice, in the middle of the launch screen: the
    /// button was pressed, and the two kinds of content come up.
    OnboardingBegin,
    /// One of the two kinds was picked: 0 the green-screen shorts, 1 the
    /// Minecraft clips. Where the database goes is asked for next, and
    /// the answer comes back as [`StartMsg::OnboardingFolderChosen`].
    OnboardingChoose(i32),
    /// The folder the database picker answered with, for the kind the
    /// pane was last offered.
    OnboardingFolderChosen(PathBuf),
    /// Import a database that already exists - from another machine, or a
    /// backup, or one this app lost sight of when its folder went away.
    /// The picker is put up, and its answer comes back as
    /// [`StartMsg::OnboardingImportChosen`].
    OnboardingImport,
    /// The folder Import was answered with.
    OnboardingImportChosen(PathBuf),
    /// The follow-up's Tune: every segment of the kind just chosen is
    /// tuned now, on the settings' Production page - the overlay comes
    /// down and the settings open on that page.
    OnboardingTune,
    /// The follow-up's other answer: the defaults are taken as they
    /// stand, and the first run is done.
    OnboardingDefault,
    /// A channel's Generate was pressed: the one press - a clip of the
    /// channel's pool picked at random, fetched, made into a project,
    /// written as a video. `id` is the channel's.
    ChannelGenerate(String),
    /// The stop of the press that is running.
    ChannelGenerateCancel,
    /// The running press said where it has got.
    ChannelStep(automate::Step),
    /// The running press ended, however it ended.
    ChannelFinished {
        result: Result<automate::Made, automate::Fault>,
    },
    /// A channel's card was clicked: the channel's sheet comes up -
    /// the clips of its pool, the link that joins it, its own verbs.
    ChannelOpen(String),
    /// The channel's sheet goes down.
    ChannelClose,
    /// The sheet's form: a clip's name and link, joined to the pool.
    ChannelSourceAdd {
        name: String,
        url: String,
    },
    /// One of the pool's rows was taken out.
    ChannelSourceRemove(String),
    /// The sheet's Tune: the settings open on the Production page, on
    /// this channel's recipe.
    ChannelTune(String),
    /// The channel goes, its made videos staying where they are. The
    /// confirmation sheet asks first.
    ChannelRemove(String),
    /// The add-a-channel tile: the sheet comes up.
    ChannelAddOpen,
    /// The sheet's kind choice: 0 the green-screen, 1 the Minecraft.
    ChannelAddKind(i32),
    /// The sheet's name, as typed.
    ChannelAddName(String),
    /// The sheet's Create.
    ChannelAddCreate,
    /// The add-a-channel sheet goes down.
    ChannelAddClose,
}

/// The projects in the order they were last opened, newest first.
pub const SORT_RECENT: i32 = 0;
/// The projects by name, A to Z.
pub const SORT_NAME: i32 = 1;

/// The recents the grid shows: those whose name or folder holds every
/// word of the query, ignoring case, newest first or by name. A missing
/// folder is found and sorted like any other.
pub fn shown<'a>(
    recents: &'a [projects::Recent],
    query: &str,
    sort: i32,
) -> Vec<&'a projects::Recent> {
    let words: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
    let mut shown: Vec<&projects::Recent> = recents
        .iter()
        .filter(|recent| {
            let name = recent.info.name.to_lowercase();
            let path = recent.info.path.to_lowercase();
            words
                .iter()
                .all(|word| name.contains(word.as_str()) || path.contains(word.as_str()))
        })
        .collect();
    if sort == SORT_NAME {
        shown.sort_by_cached_key(|recent| recent.info.name.to_lowercase());
    }
    shown
}

/// The official site, which the guides and the developer docs are pages of:
/// the same site as [`HOME`], under its own paths.
const SITE: &str = "https://concatapp.com";
/// Concat's home on the web: its library and its forum.
const HOME: &str = "https://concatapp.com/";
/// The repository: the code, the issues, the releases.
pub const REPOSITORY: &str = "https://github.com/jub0t/Concat";

/// Where each of the launch screen's links goes, by the name the screen
/// sends. One table, so a moved page is one line here. Every address is a
/// page of the website's own content - src/content/guides in its
/// repository - or the repository's, and None for a name nobody sends.
/// "shortcuts" is not here: it opens Settings, not a page.
pub fn link(name: &str) -> Option<String> {
    Some(match name {
        "guides" => format!("{SITE}/guides/"),
        "report" => format!("{SITE}/guides/report-a-problem/"),
        "github" => REPOSITORY.to_owned(),
        // The gradient card: Concat's home on the web.
        "website" => HOME.to_owned(),
        // The invite the README carries.
        "discord" => "https://discord.gg/DVuPfpXfqP".to_owned(),
        // The notes for the release this build is, under the tag the
        // release workflow pushes.
        "release-notes" => format!("{REPOSITORY}/releases/tag/v{}", env!("CARGO_PKG_VERSION")),
        _ => return None,
    })
}

/// The first-run choice, in the middle of the launch screen: what the
/// app will make, and where its database lives. One overlay, two
/// questions: the button that asks the first, the two cards that answer
/// it, the folder the answer's database goes in - and the import verb
/// under the cards, which is the way a database that already exists -
/// from another machine, a backup, a folder this app lost sight of -
/// becomes this app's own again.
///
/// [`Onboarding::needed`] is set once, in the studio's making: no content
/// type known - one the database holds, or the settings remember while
/// no database does - is the whole of "first run". Down again after the
/// choice lands, wherever it landed: made, imported, or kept in the
/// settings on a portable build.
pub struct Onboarding {
    /// The choice is asked: the overlay is up. Nothing else on the launch
    /// screen can be reached under it - there is nothing there yet to
    /// reach, which is why the choice is asked before anything else.
    pub needed: bool,
    /// The two cards are up: the button was pressed.
    pub choosing: bool,
    /// The choice has landed - made, or kept in the settings on a
    /// portable build - and the follow-up is asked on the same card:
    /// tune every segment now, or take the defaults. Asked in the
    /// moment of the choice and not held for another visit, because
    /// the Production page it opens is reachable from the settings
    /// column any day after.
    pub tuning: bool,
    /// What the picker is out for, while it is up: the kind just picked,
    /// waiting for the folder its database goes in.
    pub content: Option<ContentType>,
    /// Non-empty: the notice under the cards, as the fault was said in
    /// the interface's language. A picker dismissed says nothing - it
    /// changed nothing.
    pub error: String,
}

impl Default for Onboarding {
    fn default() -> Self {
        Self {
            needed: false,
            choosing: false,
            tuning: false,
            content: None,
            error: String::new(),
        }
    }
}

impl Onboarding {
    /// The overlay as Slint shows it.
    pub fn data(&self) -> OnboardingData {
        OnboardingData {
            needed: self.needed,
            choosing: self.choosing,
            tuning: self.tuning,
            error: self.error.as_str().into(),
        }
    }
}

/// The sheet on the launch screen.
pub struct StartPane {
    /// The sheet is up. Down again once the project it describes opens,
    /// and not before: a create that fails keeps the form, and its notice,
    /// on screen.
    pub composing: bool,
    pub name: String,
    /// Whether `name` is the person's: typed into the field, and not
    /// blank or a name of the sheet's own. A name the sheet made up moves
    /// on whenever the sheet comes up - past the folders already there,
    /// and into the language chosen since - whatever language it was made
    /// in; the person's is kept as typed.
    typed: bool,
    pub location: String,
    /// Index into [`ASPECTS`].
    pub aspect: usize,
    /// Index into [`SIZES`], or one past its end for a custom frame.
    pub size: usize,
    /// Index into [`RATES`], or one past its end for a custom rate.
    pub rate: usize,
    /// The custom frame, even on both sides; seeded from the preset that
    /// was picked when Custom was, so the fields start from a real frame.
    pub custom_size: (u32, u32),
    /// The custom rate, as an exact fraction.
    pub custom_rate: (i64, i64),
    /// What shows where no picture covers the frame (#456): black, as
    /// every project before it had.
    pub canvas: [u8; 4],
    pub busy: bool,
    pub error: String,
    /// The projects' search, as typed; empty shows them all.
    pub query: String,
    /// [`SORT_RECENT`] or [`SORT_NAME`].
    pub sort: i32,
    /// Media dropped on the launch screen, waiting for the project the
    /// sheet is about to make: imported into it once it opens, and let go
    /// if the sheet is put down instead.
    pub dropped: Vec<PathBuf>,
    /// The first-run choice, in the middle of the screen; see [`Onboarding`].
    pub onboarding: Onboarding,
    /// The person's channels, read at the launch and re-read whenever one
    /// is made, removed, or generates; see `channel.rs` in the engine for
    /// what a channel is.
    pub channels: Vec<Channel>,
    /// The clips and the made clips of each channel, read alongside the
    /// registry: reading every pool on every publish would be IO on the
    /// window's thread for numbers that change only when a channel does.
    pub counts: HashMap<String, (usize, usize)>,
    /// The channel whose sheet is up: its clips, the form that joins
    /// another, and the notice of the last thing that did not take.
    pub channel_sheet: Option<ChannelSheet>,
    /// The one press at a time, and where it has got. One, not a map: two
    /// presses at once would fetch two clips and write two videos in one
    /// folder, and the one-at-a-time rule is the simpler thing to say.
    pub generating: Option<Generation>,
    /// The add-a-channel sheet.
    pub channel_add: ChannelAdd,
}

/// The channel whose sheet is up, and everything the sheet shows of it.
#[derive(Default)]
pub struct ChannelSheet {
    /// The channel itself.
    pub channel: Channel,
    /// The clips of its pool, with which are made.
    pub sources: Vec<SourceRow>,
    /// The new clip's name and link, as typed and not yet joined.
    pub name_draft: String,
    pub url_draft: String,
    /// Non-empty: the notice under the verbs.
    pub error: String,
}

/// One clip of the pool, as the sheet's list holds it: the clip, and
/// whether a video of it has been made already - the no-repeat rule,
/// visible on the row.
#[derive(Clone)]
pub struct SourceRow {
    /// The clip itself.
    pub source: sources::Source,
    /// A video of it has been made.
    pub used: bool,
}

/// The one press at a time, and where it has got.
pub struct Generation {
    /// The channel being made a video of.
    pub channel: Channel,
    /// 0 fetching the clip, 1 making the project, 2 writing the video.
    pub stage: u8,
    /// 0 to 1 of the stage - bytes of the whole, frames of the whole.
    pub fraction: f32,
    /// The press's stop, asked by the card or the sheet that started it.
    pub cancel: Arc<AtomicBool>,
}

/// The add-a-channel sheet: the kind taken and the name as typed.
pub struct ChannelAdd {
    /// The sheet is up.
    pub open: bool,
    /// The kind the new channel makes.
    pub kind: ContentType,
    /// The name, as typed; it opens on the kind's own words.
    pub name: String,
    /// Non-empty: the notice under the form.
    pub error: String,
}

impl Default for ChannelAdd {
    fn default() -> Self {
        Self {
            open: false,
            kind: ContentType::GreenScreen,
            name: String::new(),
            error: String::new(),
        }
    }
}

impl Default for StartPane {
    fn default() -> Self {
        Self {
            composing: false,
            name: untitled_word(),
            typed: false,
            location: default_location(),
            aspect: 0,
            // 1080p, not the first of the three. The size everything else
            // in the app assumes, and the one a phone and a desk agree on.
            size: 1,
            rate: 3,
            custom_size: (1920, 1080),
            custom_rate: (30, 1),
            canvas: [0, 0, 0, 255],
            busy: false,
            error: String::new(),
            query: String::new(),
            sort: SORT_RECENT,
            dropped: Vec::new(),
            onboarding: Onboarding::default(),
            channels: Vec::new(),
            counts: HashMap::new(),
            channel_sheet: None,
            generating: None,
            channel_add: ChannelAdd::default(),
        }
    }
}

/// Puts the folder the last project went in into the sheet's Location in
/// place of `default`, once a thread of its own has found it is still a
/// folder. Looking can take the system's network time-out - tens of
/// seconds for a mapped drive whose share is offline - so the launch never
/// waits on it: until the answer, and when the folder is gone or the look
/// never comes back, the sheet offers the default. A Location typed or
/// chosen meanwhile is left as it is.
pub fn offer_remembered_folder(prefs: &crate::prefs::Preferences, default: &str) {
    if prefs.last_project_location.is_none() {
        return;
    }
    let prefs = prefs.clone();
    let default = default.to_owned();
    let looked = std::thread::Builder::new()
        .name("project folder".to_owned())
        .spawn(move || {
            let Some(folder) = prefs.project_folder().map(str::to_owned) else {
                log::info!(
                    "start: the folder the last project went in is not there now; new projects go in the default"
                );
                return;
            };
            crate::host::on_ui(move |studio, _, _| {
                if studio.start.location == default && !studio.start.busy {
                    studio.start.location = folder;
                }
            });
        });
    if let Err(error) = looked {
        log::warn!(
            "start: wanted to look for the folder the last project went in and could not start a thread to ({error}); new projects go in the default"
        );
    }
}

/// Where a new project goes unless told otherwise; see [`location_on`].
fn default_location() -> String {
    location_on(dirs::desktop_dir(), home_folder)
}

/// Where a new project goes: a Concat folder on the desktop. The desktop
/// the system names, not `~/Desktop`: on Windows OneDrive often moves it,
/// and on Linux it is called what the desktop's language calls it.
fn location_on(desktop: Option<PathBuf>, home: impl Fn(&str) -> String) -> String {
    desktop
        .map(|desktop| desktop.join("Concat").to_string_lossy().into_owned())
        .unwrap_or_else(|| home("Desktop/Concat"))
}

/// What a project is called before anyone names it, in the interface's
/// language: the sheet's suggestion, numbered when taken, and the
/// window's name for the project before one opens.
pub fn untitled_word() -> String {
    t("common.untitledProject")
}

/// Whether `name` is one this sheet made up rather than one somebody
/// typed: "Untitled project", or that with a number after it.
fn is_untitled(name: &str) -> bool {
    let name = name.trim();
    let word = untitled_word();
    name.is_empty()
        || name == word
        || name
            .strip_prefix(word.as_str())
            .and_then(|rest| rest.strip_prefix(' '))
            .is_some_and(|number| number.parse::<u32>().is_ok_and(|n| n >= 2))
}

/// The first of "Untitled project", "Untitled project 2", ... whose folder
/// is not `taken`. A second new project in the same place used to be
/// refused as "already exists" until it was renamed by hand.
/// https://github.com/jub0t/Concat/issues/151
fn first_free_untitled(taken: impl Fn(&str) -> bool) -> String {
    let word = untitled_word();
    std::iter::once(word.clone())
        .chain((2u32..).map(|count| format!("{word} {count}")))
        .find(|name| !taken(&projects::folder_name(name)))
        .expect("the numbers do not run out")
}

/// The rows of the pool as the sheet holds them: the clip, and whether a
/// video of it has been made already - the no-repeat rule, visible on
/// every row.
fn rows_of(pool: &[sources::Source], history: &[String]) -> Vec<SourceRow> {
    pool.iter()
        .map(|source| SourceRow {
            used: history.iter().any(|id| id == &source.id),
            source: source.clone(),
        })
        .collect()
}

/// `done` of `all`, as a share the progress bars can hold. Nothing
/// known of the whole is no share at all, rather than a guess at one.
fn share(done: u64, all: u64) -> f32 {
    u32::try_from(all)
        .ok()
        .filter(|all| *all > 0)
        .and_then(|all| {
            let share = done as f64 / f64::from(all);
            (share >= 0.0 && share <= 1.0).then_some(share as f32)
        })
        .unwrap_or(0.0)
}

/// A channel's one line of life, in the language chosen: how many clips
/// its pool holds, and how many videos it has made of them. A pool with
/// nothing in it says what the person is waiting to do.
fn count_line(clips: usize, made: usize) -> slint::SharedString {
    if clips == 0 {
        t("channels.noClips").into()
    } else {
        tf(
            "channels.countLine",
            &[&clips.to_string(), &made.to_string()],
        )
        .into()
    }
}

/// The kind's own words, as the add-a-channel sheet and the first
/// channel of the choice name a channel of the kind: the same words the
/// first-run choice's cards carry.
fn kind_words(kind: ContentType) -> String {
    match kind {
        ContentType::GreenScreen => t("onboarding.greenScreen"),
        ContentType::Minecraft => t("onboarding.minecraftClips"),
    }
}

impl StartPane {
    /// Applies one message. The studio is the rest of the window; while
    /// this runs the studio's copy of the pane is a blank it must not read.
    pub fn update(&mut self, msg: StartMsg, studio: &mut Studio) {
        match msg {
            StartMsg::Compose => self.compose(),
            StartMsg::Dismiss => {
                self.composing = false;
                // The notice belongs to the attempt it reported on, not to
                // the next time the sheet comes up; and so do the files
                // dropped to start it.
                self.error.clear();
                self.dropped.clear();
            }
            StartMsg::NameEdited(name) => self.name_edited(name),
            StartMsg::LocationEdited(path) => self.location = path,
            StartMsg::AspectChanged(index) => {
                self.aspect = (index.max(0) as usize).min(ASPECTS.len() - 1);
            }
            StartMsg::SizeChanged(index) => {
                let index = (index.max(0) as usize).min(SIZES.len());
                if index == SIZES.len() && !self.custom_frame() {
                    self.custom_size = self.frame();
                }
                self.size = index;
            }
            StartMsg::RateChanged(index) => {
                let index = (index.max(0) as usize).min(RATES.len());
                if index == RATES.len() && !self.custom_rate_on() {
                    self.custom_rate = self.rate();
                }
                self.rate = index;
            }
            StartMsg::CustomWidth(width) => {
                self.custom_size = custom_frame(width, self.custom_size.1 as f32);
            }
            StartMsg::CustomHeight(height) => {
                self.custom_size = custom_frame(self.custom_size.0 as f32, height);
            }
            StartMsg::CustomFps(fps) => self.custom_rate = custom_rate(f64::from(fps)),
            StartMsg::CanvasChanged(canvas) => self.canvas = canvas,
            StartMsg::DismissError => self.error.clear(),
            // The picker runs with the studio unborrowed and answers as a
            // message of its own; see `host::after_dialog`.
            StartMsg::Browse => {
                let title = t("start.whereShouldProjectFolder");
                let current = self.location.clone();
                crate::host::after_dialog(
                    move || platform::pick_folder(&title, &current),
                    |studio, _, _, folder| {
                        studio.handle(crate::panes::Msg::Start(StartMsg::FolderChosen(
                            folder.to_string_lossy().into_owned(),
                        )));
                    },
                );
            }
            StartMsg::FolderChosen(folder) => self.location = folder,
            StartMsg::Create => self.create(studio),
            StartMsg::Open => self.open(),
            StartMsg::OpenChosen(folder) => Self::open_chosen(&folder, &self.location, studio),
            // Anything but a draft says it is not one, rather than that it is
            // no Concat project.
            StartMsg::CapcutChosen(folder) => {
                Self::import_capcut(&folder, &self.location, studio);
            }
            StartMsg::ImportCapcut => {
                let title = t("start.importCapcut");
                let drafts = concat_host::capcut::drafts_folder()
                    .map(|folder| folder.to_string_lossy().into_owned())
                    .unwrap_or_default();
                crate::host::after_dialog(
                    move || platform::pick_folder(&title, &drafts),
                    |studio, _, _, folder| {
                        studio.handle(crate::panes::Msg::Start(StartMsg::CapcutChosen(folder)));
                    },
                );
            }
            // Both of the grid's verbs report through the toast, as Open
            // does: the sheet is down while a card is pressed, and a notice
            // inside it would go unseen.
            StartMsg::OpenRecent(path) => {
                // A folder that has gone says so in words, not as the
                // manifest file it could not read.
                if !projects::is_project(Path::new(&path)) {
                    studio.notify(&tf("start.folderMissing", &[&path]), true);
                    studio.recents = projects::recents(&studio.host.dirs.config);
                    return;
                }
                if let Err(error) = studio.open_project_at(&path) {
                    studio.notify(&error, true);
                }
            }
            StartMsg::ForgetRecent(path) => {
                if let Err(error) = projects::forget(&studio.host.dirs.config, &path) {
                    studio.notify(&error, true);
                }
                studio.recents = projects::recents(&studio.host.dirs.config);
            }
            StartMsg::RevealRecent(path) => {
                if let Err(error) = platform::reveal(&path) {
                    studio.notify(&error, true);
                }
            }
            StartMsg::SearchEdited(query) => self.query = query,
            StartMsg::Sort(sort) => {
                self.sort = if sort == SORT_NAME {
                    SORT_NAME
                } else {
                    SORT_RECENT
                };
            }
            StartMsg::Link(name) => {
                if name == "shortcuts" {
                    use crate::panes::settings::{SHORTCUTS_PAGE, SettingsMsg};
                    studio.handle(crate::panes::Msg::Settings(SettingsMsg::Open));
                    studio.handle(crate::panes::Msg::Settings(SettingsMsg::PageChanged(
                        SHORTCUTS_PAGE,
                    )));
                    return;
                }
                let Some(url) = link(&name) else {
                    log::warn!(
                        "start: the launch screen asked for a link called {name:?}, which there is none of; nothing opened"
                    );
                    return;
                };
                if let Err(error) = platform::open_link(&url) {
                    studio.notify(&tf("start.couldNotOpenLink", &[&url, &error]), true);
                }
            }
            StartMsg::Dropped(paths) => self.dropped_on(paths, studio),
            StartMsg::OnboardingBegin => {
                self.onboarding.choosing = true;
                self.onboarding.error.clear();
            }
            StartMsg::OnboardingChoose(index) => {
                self.onboarding_choose(index, studio);
            }
            // The folder the picker answered with, for the kind it went out
            // for; anything else - a message from nowhere, the kind's own
            // having moved on - is not acted on.
            StartMsg::OnboardingFolderChosen(folder) => {
                let Some(content) = self.onboarding.content else {
                    log::warn!(
                        "start: a database folder came back with nothing waiting for it; nothing was made"
                    );
                    return;
                };
                self.onboarding.content = None;
                match studio.make_database(&folder, content) {
                    Ok(root) => {
                        studio.notify(&tf("database.madeAt", &[&root.to_string_lossy()]), false);
                        // The choice has landed, and its own "and then?"
                        // is asked on the same card: tune every segment
                        // now, or take the defaults. The overlay stays
                        // up - `needed` stays true - with the question
                        // it is holding turned to the follow-up.
                        self.onboarding.choosing = false;
                        self.onboarding.tuning = true;
                    }
                    Err(error) => {
                        log::error!(
                            "database: making one in {} failed: {error}",
                            folder.display()
                        );
                        self.onboarding.error = tf(
                            "database.couldNotMake",
                            &[&folder.to_string_lossy(), &error],
                        );
                    }
                }
            }
            StartMsg::OnboardingImport => {
                let title = t("database.importOne");
                crate::host::after_dialog(
                    move || platform::pick_folder(&title, &home_folder("")),
                    |studio, app, _, folder| {
                        studio.handle(crate::panes::Msg::Start(StartMsg::OnboardingImportChosen(
                            folder,
                        )));
                        // What the imported database's settings prefer -
                        // its theme, its accent, its playhead - is what the
                        // window wears now, the way a launch would have put
                        // it on.
                        crate::apply_remembered_look(app, &studio.prefs);
                    },
                );
            }
            StartMsg::OnboardingImportChosen(folder) => {
                match studio.import_database(&folder) {
                    Ok(crate::studio::database::Imported::InUse(root)) => {
                        studio.notify(&tf("database.nowInUse", &[&root.to_string_lossy()]), false);
                    }
                    // The database in use was offered to itself: nothing
                    // to do, nothing lost, and the cards stay up only if
                    // the choice is still to be made.
                    Ok(crate::studio::database::Imported::Already(root)) => {
                        log::info!(
                            "database: {} was imported and is already the one in use",
                            root.display()
                        );
                    }
                    Err(said) => self.onboarding.error = said,
                }
            }
            // The follow-up's Tune: the overlay comes down and the
            // settings open on their Production page - the recipe of the
            // kind just chosen, the page every segment of it is tuned
            // on. The same pair of messages the launch screen's Keyboard
            // shortcuts card sends, because it is the same opening of
            // the same sheet on its own page.
            StartMsg::OnboardingTune => {
                self.onboarding = Default::default();
                use crate::panes::settings::{PRODUCTION_PAGE, SettingsMsg};
                studio.handle(crate::panes::Msg::Settings(SettingsMsg::Open));
                studio.handle(crate::panes::Msg::Settings(SettingsMsg::PageChanged(
                    PRODUCTION_PAGE,
                )));
            }
            // The defaults, taken as they stand: the first run is done.
            StartMsg::OnboardingDefault => {
                self.onboarding = Default::default();
            }

            // ── the channels ──────────────────────────────────────────
            // The one press: a clip of the channel's pool picked at
            // random from the ones not yet made, fetched, made into a
            // project, and written as a video. Runs on the scheduler's
            // long lane; the card says where it has got as it goes.
            StartMsg::ChannelGenerate(id) => self.channel_generate(&id, studio),
            // The stop of the press that is running: it says so when it
            // stops, and nothing is said - the person asked.
            StartMsg::ChannelGenerateCancel => {
                if let Some(run) = &self.generating {
                    run.cancel.store(true, Ordering::Relaxed);
                }
            }
            // A running press said where it has got: the card and the
            // sheet hold the stage and its share.
            StartMsg::ChannelStep(step) => {
                if let Some(run) = &mut self.generating {
                    match step {
                        automate::Step::Fetching { received, total } => {
                            run.stage = 0;
                            run.fraction = share(received, total);
                        }
                        automate::Step::Making => {
                            run.stage = 1;
                            run.fraction = 0.0;
                        }
                        automate::Step::Exporting { frame, total } => {
                            run.stage = 2;
                            run.fraction = share(frame.max(0) as u64, total.max(0) as u64);
                        }
                    }
                }
            }
            // The press ended, however it ended: the outcome said in the
            // interface's language, the counts and the recents read
            // again - a made project is in the list like any other.
            StartMsg::ChannelFinished { result } => {
                let channel = self.generating.as_ref().map(|run| run.channel.clone());
                self.generating = None;
                let name = channel
                    .as_ref()
                    .map(|channel| channel.name.as_str())
                    .unwrap_or_default();
                match result {
                    Ok(made) => studio.notify(
                        &tf(
                            "channels.videoMade",
                            &[&made.source.name, &made.video.to_string_lossy()],
                        ),
                        false,
                    ),
                    // The person stopped it, and knows: nothing is said.
                    Err(automate::Fault::Cancelled) => {
                        log::info!("channels: the press on {name} was stopped");
                    }
                    Err(automate::Fault::NoSources) => {
                        studio.notify(&t("channels.noClips"), true);
                    }
                    Err(automate::Fault::Exhausted { made }) => {
                        studio.notify(&tf("channels.allMade", &[&made.to_string()]), true);
                    }
                    Err(automate::Fault::Pool(said)) => studio.notify(&said, true),
                    Err(automate::Fault::Fetch(why)) => {
                        studio.notify(&tf("channels.wouldNotFetch", &[&why]), true);
                    }
                    Err(automate::Fault::Make(why)) => {
                        studio.notify(&tf("channels.wouldNotMake", &[&why]), true);
                    }
                    // The project was made - and is in the recents, and
                    // on the disk - and only the writing of the video
                    // failed; both facts are said.
                    Err(automate::Fault::Export { why, .. }) => {
                        studio.notify(&tf("channels.wouldNotExport", &[&why]), true);
                    }
                }
                self.channels_read(&studio.host.dirs);
                studio.recents = projects::recents(&studio.host.dirs.config);
            }
            // A channel's card: its sheet comes up, with the clips of its
            // pool read for it. A pool that will not read is the sheet's
            // own notice, and the sheet is up with nothing in it.
            StartMsg::ChannelOpen(id) => {
                let Some(channel) = self.channels.iter().find(|held| held.id == id).cloned() else {
                    return;
                };
                let mut sheet = ChannelSheet {
                    channel: channel.clone(),
                    ..Default::default()
                };
                let read = sources::list(&studio.host.dirs, &channel).and_then(|pool| {
                    sources::used(&studio.host.dirs, &channel).map(|history| (pool, history))
                });
                match read {
                    Ok((pool, history)) => sheet.sources = rows_of(&pool, &history),
                    Err(said) => sheet.error = said,
                }
                self.channel_sheet = Some(sheet);
            }
            StartMsg::ChannelClose => self.channel_sheet = None,
            // The form's Add: a clip's name and link joined to the
            // channel's pool, on the disk before the sheet shows it.
            StartMsg::ChannelSourceAdd { name, url } => {
                let Some(channel) = self
                    .channel_sheet
                    .as_ref()
                    .map(|sheet| sheet.channel.clone())
                else {
                    return;
                };
                match sources::add(&studio.host.dirs, &channel, &name, &url) {
                    Ok(_) => {
                        self.sheet_reread(&studio.host.dirs);
                        self.channels_read(&studio.host.dirs);
                    }
                    Err(said) => {
                        if let Some(sheet) = self.channel_sheet.as_mut() {
                            sheet.error = said;
                        }
                    }
                }
            }
            // One of the pool's rows was taken out: the pool is read
            // again for the sheet, the counts with it.
            StartMsg::ChannelSourceRemove(id) => {
                let Some(sheet) = self.channel_sheet.as_ref() else {
                    return;
                };
                let channel = sheet.channel.clone();
                if let Err(said) = sources::remove(&studio.host.dirs, &channel, &id) {
                    studio.notify(&said, true);
                }
                self.sheet_reread(&studio.host.dirs);
                self.channels_read(&studio.host.dirs);
            }
            // The sheet's Tune: the settings open on their Production
            // page, on this channel's recipe - every segment the channel
            // makes is tuned there.
            StartMsg::ChannelTune(id) => {
                use crate::panes::settings::{PRODUCTION_PAGE, SettingsMsg};
                let Some(channel) = self.channels.iter().find(|held| held.id == id).cloned() else {
                    return;
                };
                studio.settings.production.channel = Some(channel);
                self.channel_sheet = None;
                studio.handle(crate::panes::Msg::Settings(SettingsMsg::Open));
                studio.handle(crate::panes::Msg::Settings(SettingsMsg::PageChanged(
                    PRODUCTION_PAGE,
                )));
            }
            // The channel goes: the confirmation sheet asks first, because
            // its pool and its recipe go with it. Its made videos stay -
            // they are the person's, on the disk.
            StartMsg::ChannelRemove(id) => {
                let Some(channel) = self.channels.iter().find(|held| held.id == id).cloned() else {
                    return;
                };
                studio.confirm = Some(crate::studio::Confirm::RemoveChannel {
                    id: channel.id.clone(),
                    name: channel.name.clone(),
                });
            }
            // The add-a-channel tile: the sheet comes up on the
            // green-screen kind's own words, as the first run's choice
            // would have named it.
            StartMsg::ChannelAddOpen => {
                self.channel_add = ChannelAdd {
                    open: true,
                    kind: ContentType::GreenScreen,
                    name: t("onboarding.greenScreen"),
                    error: String::new(),
                };
            }
            // One of the two kinds taken: the name field opens on the
            // kind's own words, and the person's typing over it is kept.
            StartMsg::ChannelAddKind(index) => {
                let kind = match index {
                    0 => ContentType::GreenScreen,
                    1 => ContentType::Minecraft,
                    other => {
                        log::warn!(
                            "start: the sheet offered content type {other}, of which there is none"
                        );
                        return;
                    }
                };
                self.channel_add.kind = kind;
                self.channel_add.name = kind_words(kind);
                self.channel_add.error.clear();
            }
            StartMsg::ChannelAddName(name) => {
                self.channel_add.name = name;
            }
            // Create: the channel is made and the sheet comes down; its
            // card is in the row, and its recipe is the kind's default -
            // or the kind's own tuned one, when a build before channels
            // left one behind.
            StartMsg::ChannelAddCreate => {
                let add = std::mem::take(&mut self.channel_add);
                match channel::make(&studio.host.dirs, add.kind, &add.name) {
                    Ok(made) => {
                        studio.notify(&tf("channels.made", &[&made.name]), false);
                        self.channels_read(&studio.host.dirs);
                    }
                    Err(said) => {
                        self.channel_add = add;
                        self.channel_add.open = true;
                        self.channel_add.error = said;
                    }
                }
            }
            StartMsg::ChannelAddClose => {
                self.channel_add = Default::default();
            }
        }
    }

    /// One of the two kinds was picked. On a portable build the folder the
    /// app runs from *is* the database, and the choice is kept in the
    /// settings and that is the whole of it; anywhere else, the folder the
    /// database goes in is asked for next, and the answer comes back as
    /// [`StartMsg::OnboardingFolderChosen`].
    fn onboarding_choose(&mut self, index: i32, studio: &mut Studio) {
        let content = match index {
            0 => ContentType::GreenScreen,
            1 => ContentType::Minecraft,
            other => {
                log::warn!(
                    "start: the launch screen offered content type {other}, of which there is none"
                );
                return;
            }
        };
        if database::platform().is_none() {
            log::info!(
                "database: a portable folder is the database; the choice is kept in the settings"
            );
            self.onboarding.choosing = false;
            self.onboarding.content = None;
            self.onboarding.error.clear();
            studio.prefs.content_type = Some(content.as_str().to_owned());
            studio.prefs.save(&studio.host.dirs);
            // The follow-up on the same card, as anywhere else the
            // choice lands: tune every segment now, or take the
            // defaults.
            self.onboarding.tuning = true;
            return;
        }
        // Held while the picker is out, so the folder's answer knows what
        // it was out for.
        self.onboarding.content = Some(content);
        self.onboarding.error.clear();
        let title = t("database.chooseFolderTitle");
        crate::host::after_dialog(
            move || platform::pick_folder(&title, &home_folder("")),
            |studio, _, _, folder| {
                studio.handle(crate::panes::Msg::Start(StartMsg::OnboardingFolderChosen(
                    folder,
                )));
            },
        );
    }

    /// The name field as the person left it: only they edit it. Emptied,
    /// or left as one of the sheet's own names, it is the sheet's to
    /// suggest again.
    fn name_edited(&mut self, name: String) {
        self.typed = !is_untitled(&name);
        self.name = name;
    }

    // ── the channels ──────────────────────────────────────────────

    /// The one press, begun: the engine's `generate` on the scheduler's
    /// long lane, its stages reported onto the event loop thread as they
    /// happen, and its whole outcome answered to
    /// [`StartMsg::ChannelFinished`] on the window's own thread.
    ///
    /// One press at a time: a second press while one runs is not a
    /// racing of the first but a no-op - the rule is said by not
    /// starting it, the way the one export at a time is.
    fn channel_generate(&mut self, id: &str, studio: &mut Studio) {
        if self.generating.is_some() {
            return;
        }
        let Some(channel) = self.channels.iter().find(|held| held.id == id).cloned() else {
            return;
        };
        let cancel = Arc::new(AtomicBool::new(false));
        self.generating = Some(Generation {
            channel: channel.clone(),
            stage: 1,
            fraction: 0.0,
            cancel: Arc::clone(&cancel),
        });
        let dirs = studio.host.dirs.clone();
        log::info!(
            "channels: a video of {} begun, a clip of its {} clips picked at random",
            channel.name,
            self.counts
                .get(&channel.id)
                .map(|(clips, _)| *clips)
                .unwrap_or(0),
        );
        spawn_long(
            move || {
                let result = automate::generate(&dirs, &channel, &cancel, &mut |step| {
                    on_ui(move |studio, _, _| {
                        studio.handle(crate::panes::Msg::Start(StartMsg::ChannelStep(step)));
                    });
                });
                result
            },
            |studio, _, _, result| {
                studio.handle(crate::panes::Msg::Start(StartMsg::ChannelFinished {
                    result,
                }));
            },
        );
    }

    /// The channels and their counts, read again: called at the launch
    /// and after anything that changes them - a channel made or removed,
    /// a clip joined or taken out, a video generated. A registry that
    /// will not read is logged and the row falls to empty: the fault is
    /// the file's, and the Production page says it in its own place.
    pub fn channels_read(&mut self, dirs: &concat_host::dirs::AppDirs) {
        match channel::list(dirs) {
            Ok(channels) => {
                self.channels = channels;
                if self.channel_sheet.is_some()
                    && let Some(sheet) = &self.channel_sheet
                    && !self.channels.iter().any(|held| held.id == sheet.channel.id)
                {
                    // The channel whose sheet is up went - by its own
                    // Remove, on another window - and the sheet goes too.
                    self.channel_sheet = None;
                }
            }
            Err(said) => {
                log::warn!("channels: {said}; the row is empty this time");
                self.channels.clear();
            }
        }
        let mut counts = HashMap::new();
        for channel in &self.channels {
            let clips = sources::list(dirs, channel)
                .map(|pool| pool.len())
                .unwrap_or(0);
            let made = sources::used(dirs, channel)
                .map(|history| history.len())
                .unwrap_or(0);
            counts.insert(channel.id.clone(), (clips, made));
        }
        self.counts = counts;
    }

    /// The sheet's pool, read again: after a clip is joined or taken out,
    /// the list the sheet shows is the pool on the disk.
    fn sheet_reread(&mut self, studio: &Studio) {
        let Some(sheet) = self.channel_sheet.as_mut() else {
            return;
        };
        let channel = sheet.channel.clone();
        sheet.error.clear();
        match sources::list(&studio.host.dirs, &channel).and_then(|pool| {
            let history = sources::used(&studio.host.dirs, &channel)?;
            Ok((pool, history))
        }) {
            Ok((pool, history)) => sheet.sources = rows_of(&pool, &history),
            Err(said) => {
                sheet.sources.clear();
                sheet.error = said;
            }
        }
        // The form's fields go with the clip they joined: a second clip
        // is never the first one's name over again.
        sheet.name_draft.clear();
        sheet.url_draft.clear();
    }

    /// The channels as the row shows them: every card's name, kind mark
    /// and count line, and the stage of the press that may be running on
    /// it - the running one's own channel, and no other's.
    pub fn channels_data(&self) -> Vec<ChannelData> {
        self.channels
            .iter()
            .map(|channel| {
                let (clips, made) = self.counts.get(&channel.id).copied().unwrap_or((0, 0));
                let (generating, stage, progress) = match &self.generating {
                    Some(run) if run.channel.id == channel.id => {
                        (true, run.stage as i32, run.fraction)
                    }
                    _ => (false, 0, 0.0),
                };
                ChannelData {
                    id: channel.id.as_str().into(),
                    name: channel.name.as_str().into(),
                    kind: channel.kind_index(),
                    count: count_line(clips, made),
                    generating,
                    stage,
                    progress,
                }
            })
            .collect()
    }

    /// The sheet of the channel that is up, as the sheet shows it: the
    /// channel's name, its line of life, the press that may be running
    /// on it, and the form's drafts.
    pub fn channel_sheet_data(&self) -> ChannelSheetData {
        let Some(sheet) = self.channel_sheet.as_ref() else {
            return ChannelSheetData::default();
        };
        let (clips, made) = self
            .counts
            .get(&sheet.channel.id)
            .copied()
            .unwrap_or_default();
        let (generating, stage, progress) = match &self.generating {
            Some(run) if run.channel.id == sheet.channel.id => {
                (true, run.stage as i32, run.fraction)
            }
            _ => (false, 0, 0.0),
        };
        ChannelSheetData {
            open: true,
            name: sheet.channel.name.as_str().into(),
            count: count_line(clips, made),
            generating,
            stage,
            progress,
            error: sheet.error.as_str().into(),
            source_name: sheet.name_draft.as_str().into(),
            source_url: sheet.url_draft.as_str().into(),
        }
    }

    /// The clips of the channel whose sheet is up, as the sheet lists
    /// them: their names, their links, and whether a video of each has
    /// been made.
    pub fn source_rows_data(&self) -> Vec<SourceRowData> {
        let Some(sheet) = self.channel_sheet.as_ref() else {
            return Vec::new();
        };
        sheet
            .sources
            .iter()
            .map(|row| SourceRowData {
                id: row.source.id.as_str().into(),
                name: row.source.name.as_str().into(),
                url: row.source.url.as_str().into(),
                used: row.used,
            })
            .collect()
    }

    /// The add-a-channel sheet as it stands.
    pub fn channel_add_data(&self) -> ChannelAddData {
        ChannelAddData {
            open: self.channel_add.open,
            kind: match self.channel_add.kind {
                ContentType::GreenScreen => 0,
                ContentType::Minecraft => 1,
            },
            name: self.channel_add.name.as_str().into(),
            error: self.channel_add.error.as_str().into(),
        }
    }

    /// Puts the sheet up. A name somebody typed is kept for next time; one
    /// the sheet made up is made again, in the language the interface is
    /// in now, past the folders already in the location: the one made at
    /// start-up, or before the language last changed, is no longer right.
    fn compose(&mut self) {
        self.composing = true;
        if !self.typed {
            self.name = self.free_untitled();
        }
    }

    /// Files or folders dropped on the launch screen. A project folder
    /// among them opens, the first if there are several, as Open would;
    /// anything else is media, and puts up the new-project sheet with the
    /// files waiting to go into the project it makes.
    fn dropped_on(&mut self, paths: Vec<PathBuf>, studio: &mut Studio) {
        if self.busy {
            return;
        }
        if let Some(folder) = paths
            .iter()
            .find(|path| projects::is_project(path) || concat_host::capcut::is_draft(path))
        {
            self.dropped.clear();
            self.composing = false;
            Self::open_chosen(folder, &self.location, studio);
            return;
        }
        let media: Vec<PathBuf> = paths.into_iter().filter(|path| path.is_file()).collect();
        if media.is_empty() {
            studio.notify(&t("start.dropNothingToOpen"), true);
            return;
        }
        // A second drop while the sheet is up adds to the first.
        for path in media {
            if !self.dropped.contains(&path) {
                self.dropped.push(path);
            }
        }
        if !self.composing {
            self.update(StartMsg::Compose, studio);
        }
    }

    /// Makes the project the sheet describes and opens it. The sheet comes
    /// down with the project open behind it; a failure leaves it up, with
    /// the reason in its notice.
    fn create(&mut self, studio: &mut Studio) {
        let name = self.name.trim().to_owned();
        let name = if name.is_empty() {
            self.free_untitled()
        } else {
            name
        };
        let (width, height) = self.frame();
        let (num, den) = self.rate();
        // A space typed or pasted around the folder is never part of it: it
        // would make a folder of that name beside the one meant.
        let location = self.location.trim().to_owned();
        if location.is_empty() {
            self.error = t("start.chooseWhereProjectFolder");
            return;
        }
        let made = projects::create(&location, &name, width, height, num, den, self.canvas)
            .inspect_err(|error| {
                log::error!(
                    "project: making {name} failed: {error}; the new-project sheet stays up"
                );
            });
        let project = made.as_ref().ok().map(|info| PathBuf::from(&info.path));
        let opened = made.and_then(|info| studio.open_project(info));
        self.busy = false;
        match opened {
            Ok(()) => {
                self.composing = false;
                self.error.clear();
                // A typed name is spent once its project is made: kept, the
                // next new project would be refused as already there.
                self.typed = false;
                // The next new project starts where this one went, as an
                // absolute folder, at the next launch too.
                if let Some(project) = project
                    && studio.prefs.remember_project_folder(&project)
                {
                    studio.prefs.save(&studio.host.dirs);
                }
                self.location = location;
                // What was dropped to start it goes in, the way an import
                // does: probed on a worker, with its own notice.
                let dropped = std::mem::take(&mut self.dropped);
                if !dropped.is_empty() {
                    studio.handle(crate::panes::Msg::Media(
                        crate::panes::media_bin::MediaMsg::Import(dropped),
                    ));
                }
            }
            Err(error) => self.error = error,
        }
    }

    /// Opens a project folder that already exists.
    ///
    /// The folder is checked before it is read, so picking the wrong one
    /// says which folder and what was wrong with it rather than reporting a
    /// missing file by its path — which is what `projects::open` has to say
    /// about a folder that was never a project in the first place.
    ///
    /// This is also what File › Open project does, from the menu bar of a
    /// window that already has a project in it. That is why it reports
    /// through the toast rather than through the sheet's notice: the sheet
    /// is down when this is pressed, and half the presses of this never see
    /// the launch screen at all.
    ///
    /// The picker runs with the studio unborrowed, as Browse's does, and
    /// the folder comes back as [`StartMsg::OpenChosen`]; see
    /// `host::after_dialog`.
    fn open(&self) {
        let title = t("start.openAProject");
        let current = self.location.clone();
        crate::host::after_dialog(
            move || platform::pick_folder(&title, &current),
            |studio, _, _, folder| {
                studio.handle(crate::panes::Msg::Start(StartMsg::OpenChosen(folder)));
            },
        );
    }

    /// The folder Open was answered with: checked, then opened. A CapCut
    /// draft is made a project of first, under `location` - where a new
    /// project goes - and the draft itself is left as it was (#477).
    fn open_chosen(folder: &Path, location: &str, studio: &mut Studio) {
        let path = folder.to_string_lossy().into_owned();
        if !projects::is_project(folder) && concat_host::capcut::is_draft(folder) {
            Self::import_capcut(folder, location, studio);
            return;
        }
        if !projects::is_project(folder) {
            studio.notify(&tf("start.notConcatProjectFolder", &[&path]), true);
            return;
        }
        if let Err(error) = studio.open_project_at(&path) {
            studio.notify(&error, true);
        }
    }

    /// Makes a project of the CapCut draft in `folder` and opens it, saying
    /// how much of it came across: what did not is named in the log.
    fn import_capcut(folder: &Path, location: &str, studio: &mut Studio) {
        let imported = concat_host::capcut::import(folder, location);
        match imported {
            Ok(import) => {
                let left = import.notes.len();
                if let Err(error) = studio.open_project(import.project) {
                    studio.notify(&error, true);
                    return;
                }
                let said = if left == 0 {
                    t("start.capcutImported")
                } else {
                    tf("start.capcutImportedSome", &[&left])
                };
                studio.notify(&said, false);
            }
            Err(error) => {
                log::error!(
                    "project: making a project of the draft {} failed: {error}; nothing was made",
                    folder.display()
                );
                studio.notify(&tf("start.capcutImportFailed", &[&error]), true);
            }
        }
    }

    /// The first untitled name with no folder of that name where the sheet
    /// says the project goes. Any folder counts, not only a project: a new
    /// project is not made inside something that is already there.
    fn free_untitled(&self) -> String {
        let location = self.location.trim();
        if location.is_empty() {
            return untitled_word();
        }
        first_free_untitled(|folder| Path::new(location).join(folder).exists())
    }

    /// Whether the frame is typed rather than picked.
    fn custom_frame(&self) -> bool {
        self.size >= SIZES.len()
    }

    /// Whether the rate is typed rather than picked.
    fn custom_rate_on(&self) -> bool {
        self.rate >= RATES.len()
    }

    /// The frame the sheet describes: the typed one, or the shape at the
    /// size.
    fn frame(&self) -> (u32, u32) {
        if self.custom_frame() {
            self.custom_size
        } else {
            frame_size(self.aspect, self.size)
        }
    }

    /// The rate the sheet describes, as an exact fraction.
    fn rate(&self) -> (i64, i64) {
        if self.custom_rate_on() {
            self.custom_rate
        } else {
            let (_, num, den) = RATES[self.rate];
            (num, den)
        }
    }

    /// The sheet as Slint shows it.
    pub fn data(&self) -> StartData {
        let (width, height) = self.frame();
        let (num, den) = self.rate();
        StartData {
            composing: self.composing,
            name: self.name.as_str().into(),
            location: self.location.as_str().into(),
            aspect: self.aspect as i32,
            size: self.size as i32,
            rate: self.rate as i32,
            size_readout: format!("{width} x {height}").into(),
            canvas: slint::Color::from_argb_u8(
                self.canvas[3],
                self.canvas[0],
                self.canvas[1],
                self.canvas[2],
            ),
            custom_width: width as f32,
            custom_height: height as f32,
            custom_fps: fps_of(num, den) as f32,
            frame_aspect: width as f32 / height.max(1) as f32,
            rate_readout: format!("{num}/{den} fps").into(),
            rate_options: slint::ModelRc::from(std::rc::Rc::new(slint::VecModel::from(
                RATES
                    .iter()
                    .map(|(label, _, _)| slint::SharedString::from(format!("{label} fps")))
                    .chain(std::iter::once(t("common.custom").into()))
                    .collect::<Vec<_>>(),
            ))),
            busy: self.busy,
            error: self.error.as_str().into(),
            dropped: self.dropped.len() as i32,
            query: self.query.as_str().into(),
            sort: self.sort,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// New projects go on the desktop the system names, or under the home
    /// folder's Desktop when it names none.
    #[test]
    fn new_projects_go_on_the_desktop() {
        let home = |name: &str| format!("/home/{name}");
        assert_eq!(
            PathBuf::from(location_on(Some(PathBuf::from("/desk")), home)),
            Path::new("/desk").join("Concat")
        );
        assert_eq!(location_on(None, home), "/home/Desktop/Concat");
    }

    /// The next untitled name skips every folder already there, and starts
    /// over at the plain name once that is free again.
    #[test]
    fn a_second_untitled_project_gets_a_name_of_its_own() {
        // The names are the interface's words: English, held so, while
        // another test may be choosing a language.
        let _english = crate::i18n::language_lock();
        assert_eq!(first_free_untitled(|_| false), "Untitled project");
        let taken = ["Untitled project", "Untitled project 2"];
        assert_eq!(
            first_free_untitled(|folder| taken.contains(&folder)),
            "Untitled project 3"
        );
        let taken = ["Untitled project 2"];
        assert_eq!(
            first_free_untitled(|folder| taken.contains(&folder)),
            "Untitled project"
        );
    }

    /// The search finds by every word, in the name or the folder, and the
    /// sort by name ignores case; the list's own order is the recent one.
    #[test]
    fn the_projects_search_and_sort() {
        let recent = |name: &str, path: &str| projects::Recent {
            info: projects::ProjectInfo {
                canvas: [0, 0, 0, 255],
                path: path.into(),
                name: name.into(),
                width: 1920,
                height: 1080,
                rate_num: 30,
                rate_den: 1,
                opened_at: 0,
            },
            present: true,
            edited_at: None,
        };
        let list = [
            recent("beach vlog", "/v/summer/beach"),
            recent("Podcast 12", "/v/pods/12"),
            recent("Apple ad", "/v/clients/apple"),
        ];
        let names = |shown: Vec<&projects::Recent>| -> Vec<String> {
            shown
                .iter()
                .map(|recent| recent.info.name.clone())
                .collect()
        };
        assert_eq!(
            names(shown(&list, "", SORT_RECENT)),
            ["beach vlog", "Podcast 12", "Apple ad"]
        );
        assert_eq!(
            names(shown(&list, "", SORT_NAME)),
            ["Apple ad", "beach vlog", "Podcast 12"]
        );
        assert_eq!(names(shown(&list, "SUMMER", SORT_RECENT)), ["beach vlog"]);
        assert_eq!(names(shown(&list, "pod 12", SORT_RECENT)), ["Podcast 12"]);
        assert!(shown(&list, "nothing", SORT_RECENT).is_empty());
    }

    /// Every link the launch screen sends goes somewhere, and the release
    /// notes are this build's tag.
    #[test]
    fn every_link_has_an_address() {
        for name in [
            "guides",
            "report",
            "github",
            "discord",
            "website",
            "release-notes",
        ] {
            assert!(
                link(name).is_some_and(|url| url.starts_with("https://")),
                "{name}"
            );
        }
        assert_eq!(
            link("release-notes").unwrap(),
            format!("{REPOSITORY}/releases/tag/v{}", env!("CARGO_PKG_VERSION"))
        );
        assert_eq!(link("nowhere"), None);
    }

    /// Only a name the sheet made up is replaced; a typed one is kept.
    #[test]
    fn only_a_made_up_name_moves_on() {
        let _english = crate::i18n::language_lock();
        for name in [
            "",
            "  ",
            "Untitled project",
            "Untitled project 2",
            "Untitled project 41",
        ] {
            assert!(is_untitled(name), "{name:?}");
        }
        for name in [
            "My film",
            "Untitled project 1",
            "Untitled project two",
            "Untitled projects",
            "Untitled project 2 final",
        ] {
            assert!(!is_untitled(name), "{name:?}");
        }
    }

    /// Composing again after a project was made in the same place offers
    /// the next free name, not the one that would be refused.
    #[test]
    fn compose_offers_a_name_that_is_free_in_the_location() {
        let _english = crate::i18n::language_lock();
        let root = std::env::temp_dir().join(format!("concat-untitled-{}", std::process::id()));
        std::fs::create_dir_all(root.join("Untitled project")).unwrap();
        let pane = StartPane {
            location: root.to_string_lossy().into_owned(),
            ..StartPane::default()
        };
        assert_eq!(pane.free_untitled(), "Untitled project 2");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The language chosen for the interface, for as long as the value
    /// lives, in a scratch config folder; English again after, whatever
    /// happens in between.
    struct Chosen {
        dirs: concat_host::AppDirs,
        root: PathBuf,
        _held: std::sync::MutexGuard<'static, ()>,
    }

    impl Chosen {
        fn language(code: &str, tag: &str) -> Chosen {
            let held = crate::i18n::language_lock();
            let root =
                std::env::temp_dir().join(format!("concat-start-{tag}-{}", std::process::id()));
            let dirs = concat_host::AppDirs::under(&root);
            crate::i18n::select(code, &dirs);
            Chosen {
                dirs,
                root,
                _held: held,
            }
        }
    }

    impl Drop for Chosen {
        fn drop(&mut self) {
            crate::i18n::select(crate::i18n::ENGLISH, &self.dirs);
            let _ = std::fs::remove_dir_all(&self.root);
        }
    }

    /// In another language the sheet suggests that language's word, then
    /// it numbered, past a folder of the word already in the location.
    #[test]
    fn the_suggested_name_is_in_the_chosen_language() {
        let chosen = Chosen::language("de", "de");
        let word = untitled_word();
        assert_eq!(word, "Unbenanntes Projekt");
        assert_eq!(first_free_untitled(|_| false), word);
        assert_eq!(
            first_free_untitled(|folder| folder == word),
            format!("{word} 2")
        );
        let location = chosen.root.join("projects");
        std::fs::create_dir_all(location.join(&word)).unwrap();
        let pane = StartPane {
            location: location.to_string_lossy().into_owned(),
            ..StartPane::default()
        };
        assert_eq!(pane.name, word);
        assert_eq!(pane.free_untitled(), format!("{word} 2"));
        let nowhere = StartPane {
            location: String::new(),
            ..StartPane::default()
        };
        assert_eq!(nowhere.free_untitled(), word);
    }

    /// A name the sheet made up in one language is still the sheet's in
    /// another: the sheet coming up again makes it afresh, in the language
    /// chosen since and past the folders there. A sheet made before the
    /// language was chosen - at start-up - does the same, so its first
    /// suggestion is never left in English.
    #[test]
    fn a_made_up_name_follows_the_language() {
        let chosen = Chosen::language(crate::i18n::ENGLISH, "follow");
        let location = chosen.root.join("projects");
        std::fs::create_dir_all(location.join("Untitled project")).unwrap();
        let mut pane = StartPane {
            location: location.to_string_lossy().into_owned(),
            ..StartPane::default()
        };
        pane.compose();
        assert_eq!(pane.name, "Untitled project 2");

        crate::i18n::select("pt-BR", &chosen.dirs);
        let word = untitled_word();
        assert_eq!(word, "Projeto sem título");
        std::fs::create_dir_all(location.join(&word)).unwrap();
        pane.compose();
        assert_eq!(pane.name, format!("{word} 2"));
    }

    /// What the person types is kept, whatever the language; blank, or
    /// left as one of the sheet's own names, it is the sheet's again.
    #[test]
    fn a_typed_name_is_kept_and_a_cleared_one_is_suggested_again() {
        let chosen = Chosen::language("fr", "typed");
        let mut pane = StartPane {
            location: chosen.root.join("projects").to_string_lossy().into_owned(),
            ..StartPane::default()
        };
        pane.name_edited("Untitled project".to_owned());
        pane.compose();
        assert_eq!(pane.name, "Untitled project", "typed, in another language");
        pane.name_edited("  ".to_owned());
        pane.compose();
        assert_eq!(pane.name, untitled_word());
        pane.name_edited(format!("{} 3", untitled_word()));
        pane.compose();
        assert_eq!(pane.name, untitled_word());
    }
}
