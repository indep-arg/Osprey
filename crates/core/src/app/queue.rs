//! The Download screen's state: the queue and the activity log.
//!
//! Adding a link queues it at once and starts a lookup (`metadata::fetch`,
//! then the thumbnail) that fills its card in; a failed lookup only leaves
//! a plainer card. Each item keeps a copy of the `Settings` it was queued
//! with, and its kind and quality can be changed on the card while it
//! waits. Items download one at a time, in order, through `runner`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use tr::tr;

use super::log::Log;
use super::task::Task;
use crate::config::{self, Browser, Kind, Quality, Settings, valid_url};
use crate::engine::{ThumbnailPlan, thumbnail_plan};
use crate::explain;
use crate::log::Level;
use crate::metadata::{self, Metadata};
use crate::provision::Paths;
use crate::runner::{self, Cancel, Event, Finish, Progress};

#[derive(Debug, Clone)]
pub enum Message {
    UrlInput(String),
    AddUrl,
    /// The clipboard, read when the window got the focus.
    Clipboard(Option<String>),
    RemoveItem(u64),
    RetryItem(u64),
    /// Stops one running item. The rest of the queue goes on.
    StopItem(u64),
    ResumeItem(u64),
    /// Tries the items that need a sign-in again, with this browser's
    /// cookies.
    UseCookies(Browser),
    ClearFinished,
    ItemKind(u64, Kind),
    ItemQuality(u64, Quality),
    /// An item, which of its lookups this is, and what it found.
    MetadataFetched(u64, u64, Result<Metadata, String>),
    ThumbnailFetched(u64, Result<Vec<u8>, String>),
    Start,
    Stop,
    /// An item's link was copied to the clipboard (the window does the
    /// copying, with [`Queue::url_of`]).
    CopyLink(u64),
    Report(Event),
}

#[derive(Debug, Clone, PartialEq)]
pub enum MetaState {
    Fetching,
    Ready(Metadata),
    Failed(String),
}

#[derive(Debug, Clone, PartialEq)]
pub enum ItemStatus {
    Queued,
    Downloading(Progress),
    Completed { path: Option<String> },
    Failed(String),
}

impl ItemStatus {
    pub fn is_finished(&self) -> bool {
        matches!(self, ItemStatus::Completed { .. } | ItemStatus::Failed(_))
    }
}

pub struct QueueItem {
    pub id: u64,
    pub url: String,
    /// The Settings page as it was when this link was queued, which is
    /// what that page promises. Kind and quality are then this item's own
    /// quick picks on its card.
    pub settings: Settings,
    pub meta: MetaState,
    /// Counts its lookups. A new one can start while the last still runs,
    /// and only the newest one's answer is used.
    lookup: u64,
    /// The thumbnail's bytes, as the site served them.
    pub thumbnail: Option<Arc<Vec<u8>>>,
    pub status: ItemStatus,
    /// How far it was when it was stopped. Kept after resuming until yt-dlp
    /// says how far it is now.
    pub paused: Option<Progress>,
    /// Stopped on its own: skipped until it is resumed or the queue is
    /// started again.
    pub held: bool,
    /// Completed, but the file couldn't hold the thumbnail.
    pub without_thumbnail: bool,
}

impl QueueItem {
    /// The last attempt, or the lookup, failed for lack of a sign-in.
    pub fn needs_cookies(&self) -> bool {
        match (&self.status, &self.meta) {
            (ItemStatus::Failed(reason), _) => explain::asks_for_cookies(reason),
            (ItemStatus::Queued, MetaState::Failed(reason)) => explain::asks_for_cookies(reason),
            _ => false,
        }
    }
}

/// What the user asked to stop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stop {
    /// The running item; the next one starts.
    Item,
    /// The whole queue.
    Queue,
}

pub struct Queue {
    paths: Paths,
    url_input: String,
    items: Vec<QueueItem>,
    next_id: u64,
    log: Log,
    /// One entry per parallel download of the *current* item, keyed by
    /// yt-dlp's slot number (a live stream fetches video and audio at once).
    progress: BTreeMap<u32, Progress>,
    /// Files yt-dlp reported finished for the current item.
    files: Vec<String>,
    current: Option<u64>,
    /// Present while a download runs, and what stops it.
    job: Option<Arc<Cancel>>,
    /// The running download is a live stream: Stop saves what it got.
    recording: bool,
    /// Set from the click until yt-dlp has ended, which takes a while when
    /// a recording is being saved.
    stopping: Option<Stop>,
    /// The current item went on to another file (the sound after the
    /// picture, say), so its progress is only that file's.
    several_files: bool,
    /// The browser picked on a row, until a lookup shows that its cookies
    /// can be read.
    trying_cookies: Option<Browser>,
    /// The same browser once one did, for the Settings page to keep.
    working_cookies: Option<Browser>,
    /// Resumed while nothing ran: starts before the others.
    next: Option<u64>,
    /// Shown next to the button when the run can't start.
    problem: Option<String>,
    /// Metadata lookups still running. Each one runs yt-dlp, which Setup
    /// must not replace underneath it (Windows refuses to).
    lookups: usize,
    /// The clipboard text last put into the link field, so a link the
    /// user cleared isn't put back every time the window gets the focus.
    offered: Option<String>,
}

impl Queue {
    pub fn new(paths: Paths) -> Self {
        Queue {
            paths,
            url_input: String::new(),
            items: Vec::new(),
            next_id: 0,
            log: Log::default(),
            progress: BTreeMap::new(),
            files: Vec::new(),
            current: None,
            job: None,
            recording: false,
            stopping: None,
            several_files: false,
            trying_cookies: None,
            working_cookies: None,
            next: None,
            problem: None,
            lookups: 0,
            offered: None,
        }
    }

    /// The link field is empty, so a copied link may be offered in it.
    pub fn wants_clipboard(&self) -> bool {
        self.url_input.trim().is_empty()
    }

    pub fn running(&self) -> bool {
        self.job.is_some()
    }

    pub fn items(&self) -> &[QueueItem] {
        &self.items
    }

    /// What is in the link field: what was typed, what the clipboard
    /// offered, or what couldn't be queued.
    pub fn url_input(&self) -> &str {
        &self.url_input
    }

    /// Why the last Add or Download did nothing, if it did nothing.
    pub fn problem(&self) -> Option<&str> {
        self.problem.as_deref()
    }

    pub fn recording(&self) -> bool {
        self.recording
    }

    /// The running item is being stopped.
    pub fn stopping(&self) -> bool {
        self.stopping.is_some()
    }

    /// The browser picked on a row whose cookies turned out to work, once.
    pub fn take_working_cookies(&mut self) -> Option<Browser> {
        self.working_cookies.take()
    }

    pub fn current(&self) -> Option<u64> {
        self.current
    }

    pub fn activity(&self) -> &Log {
        &self.log
    }

    pub fn url_of(&self, id: u64) -> Option<&str> {
        self.items
            .iter()
            .find(|i| i.id == id)
            .map(|i| i.url.as_str())
    }

    pub fn thumbnail(&self, id: u64) -> Option<Arc<Vec<u8>>> {
        self.items
            .iter()
            .find(|i| i.id == id)
            .and_then(|i| i.thumbnail.clone())
    }

    pub fn fraction(&self) -> f32 {
        queue_fraction(&self.items)
    }

    /// The folder "Open folder" shows, when it exists yet.
    pub fn output_folder(&mut self, settings: &Settings) -> Option<PathBuf> {
        let dir = settings.output_dir(&self.paths);
        if dir.is_dir() {
            return Some(dir);
        }
        let note = tr!("The output folder doesn't exist yet. It is made by the first download.");
        self.log((Level::Info, note.clone()));
        self.problem = Some(note);
        None
    }

    pub fn file_exists(&mut self, path: &str) -> bool {
        if Path::new(path).is_file() {
            return true;
        }
        let note = tr!("The file isn't there any more.");
        self.log((Level::Warn, note.clone()));
        self.problem = Some(note);
        false
    }

    /// Something to say next to the buttons, such as a link that couldn't
    /// be opened from elsewhere in the app.
    pub fn set_problem(&mut self, problem: String) {
        self.problem = Some(problem);
    }

    /// A file or a folder opened: whatever an earlier attempt said is no
    /// longer true.
    pub fn opened(&mut self) {
        self.problem = None;
    }

    /// The system couldn't open a file, a folder or a link. Shown next to
    /// the buttons, since the log is usually hidden; the system's own
    /// message goes to the log.
    pub fn open_failed(&mut self, error: &str) {
        self.log((Level::Warn, tr!("Could not open it: {e}", e = error)));
        self.problem = Some(tr!(
            "The system couldn't open it. Check that an app is set up to open it; Activity has the details."
        ));
    }

    /// yt-dlp is running for a download or a lookup, so the tools in
    /// `bin/` must be left alone.
    pub fn uses_tools(&self) -> bool {
        self.running() || self.lookups > 0
    }

    /// The window is closing: stop a running download together with
    /// everything yt-dlp started, instead of leaving it running with nobody
    /// to see it. Its `.part` file stays, so the next run resumes it.
    pub fn shutdown(&mut self) {
        if let Some(cancel) = &self.job {
            cancel.cancel();
        }
        self.persist();
    }

    /// `settings` is the Settings page's current state: what a link added
    /// now is queued with, and where "Open folder" looks.
    pub fn update(&mut self, message: Message, settings: &Settings) -> Task<Message> {
        // What changes the queue itself is saved, so closing the app (or
        // it crashing) loses nothing still to do.
        let changes_queue = matches!(
            message,
            Message::AddUrl
                | Message::RemoveItem(_)
                | Message::RetryItem(_)
                | Message::ResumeItem(_)
                | Message::UseCookies(_)
                | Message::ClearFinished
                | Message::ItemKind(..)
                | Message::ItemQuality(..)
                | Message::Report(Event::Finished(_))
        );
        let task = self.apply(message, settings);
        if changes_queue {
            self.persist();
        }
        task
    }

    fn apply(&mut self, message: Message, settings: &Settings) -> Task<Message> {
        match message {
            Message::UrlInput(value) => self.url_input = value,
            Message::Clipboard(text) => self.offer(text.as_deref().unwrap_or_default()),
            Message::AddUrl => return self.add_url(settings),
            Message::RemoveItem(id) => {
                self.items
                    .retain(|i| i.id != id || matches!(i.status, ItemStatus::Downloading(_)));
            }
            Message::RetryItem(id) => {
                if let Some(item) = self.items.iter_mut().find(|i| i.id == id) {
                    // A browser may have been chosen in Settings since.
                    if item.needs_cookies() && item.settings.cookies_browser == Browser::None {
                        item.settings.cookies_browser = settings.cookies_browser;
                        item.settings.cookies_profile = settings.cookies_profile.clone();
                    }
                    if matches!(item.status, ItemStatus::Failed(_)) {
                        item.status = ItemStatus::Queued;
                    }
                    if item.status == ItemStatus::Queued
                        && matches!(item.meta, MetaState::Failed(_))
                    {
                        return self.look_up(id);
                    }
                }
            }
            Message::StopItem(id) => {
                if self.current == Some(id) {
                    self.stop(Stop::Item);
                }
            }
            Message::ResumeItem(id) => {
                let Some(item) = self.queued_item(id) else {
                    return Task::none();
                };
                item.held = false;
                if !self.running() {
                    self.problem = None;
                    self.next = Some(id);
                    return self.run_next();
                }
            }
            Message::UseCookies(browser) => {
                // A profile name only means something to its own browser.
                let profile = if browser == settings.cookies_browser {
                    settings.cookies_profile.clone()
                } else {
                    String::new()
                };
                self.trying_cookies = Some(browser);
                let mut waiting = Vec::new();
                for item in self.items.iter_mut().filter(|i| i.needs_cookies()) {
                    item.settings.cookies_browser = browser;
                    item.settings.cookies_profile = profile.clone();
                    item.status = ItemStatus::Queued;
                    waiting.push(item.id);
                }
                return Task::batch(waiting.into_iter().map(|id| self.look_up(id)));
            }
            Message::ClearFinished => {
                self.items.retain(|i| !i.status.is_finished());
            }
            // An item that ran (or is running) keeps what it ran with.
            Message::ItemKind(id, value) => {
                if let Some(item) = self.queued_item(id)
                    && item.settings.kind != value
                {
                    // What was downloaded is of the other kind.
                    item.paused = None;
                    item.settings.kind = value;
                }
            }
            Message::ItemQuality(id, value) => {
                if let Some(item) = self.queued_item(id)
                    && item.settings.quality != value
                {
                    item.paused = None;
                    item.settings.quality = value;
                }
            }
            Message::MetadataFetched(id, lookup, result) => {
                self.lookups = self.lookups.saturating_sub(1);
                let mut thumbnail_url = None;
                if let Some(item) = self
                    .items
                    .iter_mut()
                    .find(|i| i.id == id && i.lookup == lookup)
                {
                    item.meta = match result {
                        Ok(meta) => {
                            if self.trying_cookies == Some(item.settings.cookies_browser) {
                                self.working_cookies = self.trying_cookies.take();
                            }
                            thumbnail_url = meta.thumbnail_url.clone();
                            MetaState::Ready(meta)
                        }
                        Err(e) => MetaState::Failed(e),
                    };
                }
                if let Some(url) = thumbnail_url {
                    return Task::perform(
                        move || metadata::fetch_thumbnail(&url),
                        move |result| {
                            Message::ThumbnailFetched(id, result.unwrap_or(Err(String::new())))
                        },
                    );
                }
            }
            Message::ThumbnailFetched(id, result) => {
                if let Ok(bytes) = result
                    && let Some(item) = self.items.iter_mut().find(|i| i.id == id)
                {
                    item.thumbnail = Some(Arc::new(bytes));
                }
            }
            Message::Start => return self.start(),
            Message::Stop => self.stop(Stop::Queue),
            Message::CopyLink(id) => {
                if let Some(item) = self.items.iter().find(|i| i.id == id) {
                    let url = item.url.clone();
                    // Its own link is not offered back in the link field.
                    self.offered = Some(url.clone());
                    self.log((Level::Ok, tr!("Link copied: {url}", url)));
                }
            }
            Message::Report(event) => return self.report(event),
        }
        Task::none()
    }

    /// Stops the running download. While it is still ending, stopping the
    /// queue adds to stopping the item, never the other way round.
    fn stop(&mut self, what: Stop) {
        let Some(cancel) = self.job.clone() else {
            return;
        };
        if self.stopping.is_some() {
            if what == Stop::Queue {
                self.stopping = Some(what);
            }
            return;
        }
        self.stopping = Some(what);
        if self.recording {
            self.log((Level::Warn, tr!("Stopping the recording...")));
            cancel.stop_recording();
        } else {
            self.log((Level::Warn, tr!("Stopping the download...")));
            cancel.cancel();
        }
    }

    pub fn log(&mut self, entry: (Level, String)) {
        self.log.push(entry);
    }

    fn queued_item(&mut self, id: u64) -> Option<&mut QueueItem> {
        self.items
            .iter_mut()
            .find(|i| i.id == id && i.status == ItemStatus::Queued)
    }

    /// A link copied somewhere else is put into the empty link field, ready
    /// for Add: it is never queued by itself. Only links (one, or several
    /// separated by spaces or line breaks), not ones already in the queue,
    /// and not the same text twice.
    fn offer(&mut self, text: &str) {
        let text = text.trim();
        let links: Vec<&str> = text.split_whitespace().collect();
        if !self.wants_clipboard()
            || links.is_empty()
            || !links.iter().all(|l| valid_url(l))
            || links.iter().all(|l| self.items.iter().any(|i| i.url == *l))
            || self.offered.as_deref() == Some(text)
        {
            return;
        }
        self.offered = Some(text.to_string());
        self.url_input = text.to_string();
        self.problem = None;
    }

    /// Queues what was pasted (one link, or several separated by spaces or
    /// line breaks) and starts a lookup for each. What isn't a link stays
    /// in the box; a failed lookup only leaves a plainer card.
    fn add_url(&mut self, settings: &Settings) -> Task<Message> {
        let input = std::mem::take(&mut self.url_input);
        let mut rejected = Vec::new();
        let mut duplicates = 0;
        let mut tasks = Vec::new();
        for url in input.split_whitespace() {
            if !valid_url(url) {
                rejected.push(url);
                continue;
            }
            if self.items.iter().any(|i| i.url == url) {
                duplicates += 1;
                continue;
            }
            tasks.push(self.push_item(url.to_string(), settings.clone(), ItemStatus::Queued));
        }

        self.problem = if !rejected.is_empty() {
            // What couldn't be queued stays in the box, to be fixed.
            self.url_input = rejected.join(" ");
            Some(tr!(
                "That doesn't look like a link (it should start with http)."
            ))
        } else if input.trim().is_empty() {
            Some(tr!("Paste a link first."))
        } else if duplicates > 0 {
            Some(if duplicates == 1 {
                tr!("That link is already in the queue.")
            } else {
                tr!("{n} of those links is already in the queue."
                    | "{n} of those links are already in the queue." % duplicates)
            })
        } else {
            None
        };
        Task::batch(tasks)
    }

    /// Adds an item to the end of the queue and starts its lookup.
    fn push_item(&mut self, url: String, settings: Settings, status: ItemStatus) -> Task<Message> {
        let id = self.next_id;
        self.next_id += 1;
        self.items.push(QueueItem {
            id,
            url,
            settings,
            meta: MetaState::Fetching,
            lookup: 0,
            thumbnail: None,
            status,
            paused: None,
            held: false,
            without_thumbnail: false,
        });
        self.look_up(id)
    }

    /// Asks yt-dlp for the item's title, thumbnail and formats.
    fn look_up(&mut self, id: u64) -> Task<Message> {
        let Some(item) = self.items.iter_mut().find(|i| i.id == id) else {
            return Task::none();
        };
        item.meta = MetaState::Fetching;
        item.lookup += 1;
        let number = item.lookup;
        let url = item.url.clone();
        let lookup = metadata::Lookup {
            cookies: item.settings.cookies(&self.paths),
            single_video: item.settings.playlist == crate::config::PlaylistChoice::Single,
            video_password: item.settings.video_password(),
        };
        self.lookups += 1;
        let paths = self.paths.clone();
        Task::perform(
            move || metadata::fetch(&paths, &url, &lookup),
            move |result| {
                let result = result.unwrap_or_else(|| Err(tr!("the lookup was interrupted")));
                Message::MetadataFetched(id, number, result)
            },
        )
    }

    /// Brings back the queue the app was closed with. Items that were
    /// running are queued again (their `.part` file resumes them), failed
    /// ones keep their reason, and every card is looked up again.
    pub fn restore(&mut self) -> Task<Message> {
        let saved = config::load_queue(&self.paths);
        if !saved.is_empty() {
            self.log((
                Level::Info,
                tr!("Restored {n} link from the last session."
                    | "Restored {n} links from the last session." % saved.len()),
            ));
        }
        Task::batch(saved.into_iter().map(|item| {
            let status = match item.failed {
                Some(reason) => ItemStatus::Failed(reason),
                None => ItemStatus::Queued,
            };
            let task = self.push_item(item.url, item.settings, status);
            if let (Some((downloaded, total)), Some(added)) = (item.paused, self.items.last_mut()) {
                added.paused = Some(Progress {
                    downloaded,
                    total,
                    ..Progress::default()
                });
            }
            task
        }))
    }

    /// Saves what is still to do: waiting, running (as waiting) and failed
    /// items. Finished ones are done with.
    fn persist(&mut self) {
        let items: Vec<config::SavedItem> = self
            .items
            .iter()
            .filter_map(|i| {
                let failed = match &i.status {
                    ItemStatus::Completed { .. } => return None,
                    ItemStatus::Failed(reason) => Some(reason.clone()),
                    ItemStatus::Queued | ItemStatus::Downloading(_) => None,
                };
                Some(config::SavedItem {
                    url: i.url.clone(),
                    settings: i.settings.clone(),
                    failed,
                    paused: self.halfway(i).map(|p| (p.downloaded, p.total)),
                })
            })
            .collect();
        if let Err(e) = config::save_queue(&self.paths, &items) {
            self.log((Level::Warn, tr!("Could not save the queue: {e}", e)));
        }
    }

    /// How far an unfinished item is. Without a total when the progress is
    /// only one file's of several, which would pass for the whole item's.
    fn halfway(&self, item: &QueueItem) -> Option<Progress> {
        match &item.status {
            ItemStatus::Downloading(progress) if progress.downloaded > 0 => {
                let playlist =
                    matches!(&item.meta, MetaState::Ready(meta) if meta.playlist.is_some());
                let mut progress = *progress;
                if playlist || self.several_files {
                    progress.total = None;
                }
                Some(progress)
            }
            ItemStatus::Downloading(_) | ItemStatus::Queued => item.paused,
            _ => None,
        }
    }

    fn start(&mut self) -> Task<Message> {
        if self.running() {
            return Task::none();
        }
        if !self.items.iter().any(|i| i.status == ItemStatus::Queued) {
            self.problem = Some(tr!("Add at least one link first."));
            return Task::none();
        }
        self.problem = None;
        for item in &mut self.items {
            item.held = false;
        }
        self.run_next()
    }

    /// Starts the next queued item, unless one is already running. An item
    /// whose own settings yt-dlp would refuse is marked failed and skipped,
    /// so it doesn't hold up the rest of the queue.
    fn run_next(&mut self) -> Task<Message> {
        if self.running() {
            return Task::none();
        }
        loop {
            let waiting = |i: &QueueItem| i.status == ItemStatus::Queued && !i.held;
            let first = self
                .next
                .take()
                .and_then(|id| self.items.iter().position(|i| i.id == id && waiting(i)));
            let Some(index) = first.or_else(|| self.items.iter().position(waiting)) else {
                return Task::none();
            };

            let item_settings = self.items[index].settings.clone();
            if let Some(problem) = item_settings.problems().into_iter().next() {
                self.items[index].status = ItemStatus::Failed(problem.clone());
                let url = self.items[index].url.clone();
                self.log((Level::Error, format!("{url}: {problem}")));
                continue;
            }

            let id = self.items[index].id;
            let url = self.items[index].url.clone();
            let options = item_settings.to_options(&self.paths);
            let output_dir = item_settings.output_dir(&self.paths);
            let paths = self.paths.clone();
            let cancel = Arc::new(Cancel::default());
            self.job = Some(cancel.clone());
            self.current = Some(id);
            self.items[index].status = ItemStatus::Downloading(Progress::default());
            self.progress.clear();
            self.files.clear();
            self.recording = false;
            self.stopping = None;
            self.several_files = false;

            if !self.log.is_empty() {
                self.log((Level::Info, String::new()));
            }
            self.log((Level::Download, url.clone()));
            self.log((
                Level::Info,
                tr!("Saving into: {folder}", folder = output_dir.display()),
            ));
            if let ThumbnailPlan::Skip(ext) = thumbnail_plan(&options)
                && options.embed_thumbnail
            {
                self.log((
                    Level::Info,
                    tr!("No thumbnail: a .{ext} file can't hold one.", ext),
                ));
            }

            let urls = vec![url];
            return Task::stream(move |send| {
                runner::run(
                    &paths,
                    &options,
                    Some(&output_dir),
                    &urls,
                    &cancel,
                    &mut |event| send(Message::Report(event)),
                );
            });
        }
    }

    fn report(&mut self, event: Event) -> Task<Message> {
        match event {
            Event::Log(level, line) => self.log((level, line)),
            Event::Progress(progress) => {
                let last = self.progress.insert(progress.stream, progress);
                self.several_files |= last.is_some_and(|last| last.done && !progress.done);
                let combined = combine(&self.progress);
                if let Some(id) = self.current
                    && let Some(item) = self.items.iter_mut().find(|i| i.id == id)
                {
                    item.status = ItemStatus::Downloading(combined);
                }
            }
            // Not the end of the item: a playlist reports one file per
            // video, and the item completes when yt-dlp exits.
            Event::File(path) => {
                self.log((Level::Ok, tr!("Saved: {path}", path)));
                self.files.push(path);
            }
            Event::Live => {
                self.recording = true;
                self.log((
                    Level::Info,
                    tr!("This is a live stream. Stop ends the recording and saves what it got."),
                ));
            }
            Event::Finished(finish) => {
                self.job = None;
                self.recording = false;
                self.progress.clear();
                let stopping = self.stopping.take();
                let id = self.current.take();
                let (level, message) = match &finish {
                    Finish::Completed => (
                        Level::Success,
                        match self.files.len() {
                            0 => tr!("Finished, with nothing new to download"),
                            1 => tr!("Download completed"),
                            files => tr!("Download completed ({n} file)"
                                | "Download completed ({n} files)" % files),
                        },
                    ),
                    Finish::StoppedAsConfigured => (
                        Level::Success,
                        tr!("Stopped as configured (the limit or the history said so)"),
                    ),
                    Finish::WithoutThumbnail => (
                        Level::Warn,
                        tr!("Download completed. The thumbnail couldn't be embedded in this file."),
                    ),
                    Finish::Cancelled => (
                        Level::Warn,
                        tr!(
                            "Download cancelled. A partial file was kept, so starting again resumes it."
                        ),
                    ),
                    Finish::RecordingSaved => (Level::Success, tr!("Recording stopped and saved")),
                    Finish::Failed(reason) => (Level::Error, reason.clone()),
                };
                self.log((level, message));
                let halfway = self
                    .items
                    .iter()
                    .find(|i| Some(i.id) == id)
                    .and_then(|i| self.halfway(i));
                if let Some(id) = id
                    && let Some(item) = self.items.iter_mut().find(|i| i.id == id)
                {
                    item.paused = None;
                    match &finish {
                        // The .part file is kept, so the item goes back to
                        // Queued: starting again resumes it.
                        Finish::Cancelled => {
                            item.paused = halfway;
                            item.held = stopping == Some(Stop::Item);
                            item.status = ItemStatus::Queued;
                        }
                        Finish::Failed(reason) => item.status = ItemStatus::Failed(reason.clone()),
                        Finish::Completed
                        | Finish::StoppedAsConfigured
                        | Finish::WithoutThumbnail
                        | Finish::RecordingSaved => {
                            item.without_thumbnail = finish == Finish::WithoutThumbnail;
                            item.status = ItemStatus::Completed {
                                path: self.files.last().cloned(),
                            }
                        }
                    }
                }
                // Stop ends the run however the item ended: saving a
                // recording can fail, and a download can finish first.
                let goes_on = match stopping {
                    Some(Stop::Queue) => false,
                    Some(Stop::Item) => true,
                    None => !matches!(finish, Finish::Cancelled | Finish::RecordingSaved),
                };
                if goes_on {
                    return self.run_next();
                }
            }
        }
        Task::none()
    }
}

/// How far the queue is, from 0 to 1: the completed links, plus the part
/// already downloaded of the running and paused ones when their size is
/// known. Failed links don't count.
fn queue_fraction(items: &[QueueItem]) -> f32 {
    if items.is_empty() {
        return 0.0;
    }
    let part = |progress: &Progress| progress.fraction().unwrap_or(0.0);
    let done: f32 = items
        .iter()
        .map(|item| match &item.status {
            ItemStatus::Completed { .. } => 1.0,
            ItemStatus::Downloading(progress) if progress.downloaded > 0 => part(progress),
            ItemStatus::Downloading(_) | ItemStatus::Queued => {
                item.paused.as_ref().map_or(0.0, part)
            }
            ItemStatus::Failed(_) => 0.0,
        })
        .sum();
    done / items.len() as f32
}

/// A live stream is fetched as video and audio at once, so yt-dlp reports
/// two progress lines for one download. They are added up.
fn combine(streams: &BTreeMap<u32, Progress>) -> Progress {
    let speed: f64 = streams.values().filter_map(|p| p.speed).sum();
    Progress {
        stream: 0,
        downloaded: streams.values().map(|p| p.downloaded).sum(),
        // Unknown as soon as one part doesn't know its size, which is the
        // usual case for a live stream.
        total: streams.values().map(|p| p.total).sum::<Option<u64>>(),
        speed: (speed > 0.0).then_some(speed),
        // 0 means "no idea" here, not "about to finish".
        eta: streams
            .values()
            .filter_map(|p| p.eta)
            .filter(|e| *e > 0)
            .max(),
        done: streams.values().all(|p| p.done),
    }
}

/// Debug builds only: `OSPREY_DEV_DOWNLOAD=<link>[,<link>...]` queues those
/// links and starts, so a real download can be checked without clicking.
pub fn dev_urls() -> Vec<String> {
    if !cfg!(debug_assertions) {
        return Vec::new();
    }
    let Ok(value) = std::env::var("OSPREY_DEV_DOWNLOAD") else {
        return Vec::new();
    };
    value
        .split(',')
        .map(str::trim)
        .filter(|url| valid_url(url))
        .map(str::to_string)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::tempdir;

    impl Queue {
        fn item_kind(&self, index: usize) -> Kind {
            self.items[index].settings.kind
        }
    }

    /// Closing the app with links still to do used to lose them.
    #[test]
    fn the_queue_comes_back_after_a_restart() {
        let dir = tempdir();
        let paths = Paths::new(dir.clone());
        let mut screen = Queue::new(paths.clone());
        let audio = Settings {
            kind: Kind::AudioOnly,
            ..Settings::default()
        };
        for url in [
            "https://example.com/a",
            "https://example.com/b",
            "https://example.com/c",
        ] {
            let _ = screen.update(Message::UrlInput(url.into()), &audio);
            let _ = screen.update(Message::AddUrl, &audio);
        }
        screen.items[1].status = ItemStatus::Completed { path: None };
        screen.items[2].status = ItemStatus::Failed("gone".into());
        let id = screen.items[0].id;
        // Any change to the queue saves it.
        let _ = screen.update(Message::ItemQuality(id, Quality::P720), &audio);

        let mut reopened = Queue::new(paths);
        let _ = reopened.restore();
        let restored: Vec<(&str, &ItemStatus)> = reopened
            .items
            .iter()
            .map(|i| (i.url.as_str(), &i.status))
            .collect();
        assert_eq!(
            restored,
            [
                ("https://example.com/a", &ItemStatus::Queued),
                ("https://example.com/c", &ItemStatus::Failed("gone".into())),
            ],
            "finished items are not brought back"
        );
        assert_eq!(reopened.items[0].settings.kind, Kind::AudioOnly);
        assert_eq!(reopened.items[0].settings.quality, Quality::P720);
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// A link copied from its own card and then removed is still on the
    /// clipboard, and must not come back into the link field by itself.
    #[test]
    fn a_link_copied_from_its_card_is_not_offered_back() {
        let dir = tempdir();
        let mut screen = Queue::new(Paths::new(dir.clone()));
        let settings = Settings::default();
        let link = "https://example.com/a";
        let _ = screen.update(Message::UrlInput(link.into()), &settings);
        let _ = screen.update(Message::AddUrl, &settings);
        let id = screen.items[0].id;
        let _ = screen.update(Message::CopyLink(id), &settings);
        assert!(screen.log.iter().any(|line| line.text.contains(link)));
        let _ = screen.update(Message::RemoveItem(id), &settings);
        let _ = screen.update(Message::Clipboard(Some(link.into())), &settings);
        assert_eq!(screen.url_input, "");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn parallel_downloads_are_shown_as_one() {
        let streams = BTreeMap::from([
            (
                1,
                Progress {
                    stream: 1,
                    downloaded: 20_000,
                    total: Some(50_000),
                    speed: Some(1_000.0),
                    eta: Some(30),
                    done: false,
                },
            ),
            (
                2,
                Progress {
                    stream: 2,
                    downloaded: 5_000,
                    // A live stream doesn't know its size.
                    total: None,
                    speed: Some(500.0),
                    eta: Some(0),
                    done: false,
                },
            ),
        ]);
        let all = combine(&streams);
        assert_eq!(all.downloaded, 25_000);
        assert_eq!(all.total, None, "one unknown size makes the whole unknown");
        assert_eq!(all.speed, Some(1_500.0));
        assert_eq!(all.eta, Some(30), "a zero eta means unknown, not now");
        assert!(!all.done);
    }

    #[test]
    fn adding_a_url_queues_it_and_starts_a_metadata_lookup() {
        let dir = tempdir();
        let mut screen = Queue::new(Paths::new(dir.clone()));
        let _ = screen.update(
            Message::UrlInput("https://example.com/video".into()),
            &Settings::default(),
        );
        let _ = screen.update(Message::AddUrl, &Settings::default());
        assert_eq!(screen.items.len(), 1);
        assert_eq!(screen.items[0].url, "https://example.com/video");
        assert_eq!(screen.items[0].status, ItemStatus::Queued);
        assert_eq!(screen.items[0].meta, MetaState::Fetching);
        assert_eq!(screen.url_input, "", "the input clears once queued");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_copied_link_is_offered_in_the_empty_field_but_never_queued() {
        let dir = tempdir();
        let mut screen = Queue::new(Paths::new(dir.clone()));
        let settings = Settings::default();
        let link = "https://example.com/video";
        let clipboard = |text: &str| Message::Clipboard(Some(text.into()));

        // Not a link: left alone.
        let _ = screen.update(clipboard("some copied words"), &settings);
        assert_eq!(screen.url_input, "");
        // A link: offered, not queued.
        let _ = screen.update(clipboard(&format!("  {link}\n")), &settings);
        assert_eq!(screen.url_input, link);
        assert!(screen.items.is_empty());
        // Cleared by the user: not put back for the same clipboard.
        let _ = screen.update(Message::UrlInput(String::new()), &settings);
        let _ = screen.update(clipboard(link), &settings);
        assert_eq!(screen.url_input, "");
        // Something typed is never replaced.
        let _ = screen.update(
            Message::UrlInput("https://typed.example/x".into()),
            &settings,
        );
        let _ = screen.update(clipboard("https://example.com/other"), &settings);
        assert_eq!(screen.url_input, "https://typed.example/x");
        // Already in the queue: not offered again.
        let _ = screen.update(Message::AddUrl, &settings);
        let _ = screen.update(clipboard("https://typed.example/x"), &settings);
        assert_eq!(screen.url_input, "");
        // Several links at once, as pasting them would.
        let _ = screen.update(
            clipboard("https://a.example/1 https://b.example/2"),
            &settings,
        );
        assert_eq!(screen.url_input, "https://a.example/1 https://b.example/2");
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// "Open folder" with no app to open folders did nothing visible: the
    /// reason was only in the log, which is usually hidden.
    #[test]
    fn what_could_not_be_opened_is_said_next_to_the_buttons() {
        let dir = tempdir();
        let mut screen = Queue::new(Paths::new(dir.clone()));
        screen.open_failed("Launcher \"gio\" \"open\" failed with ExitStatus(512)");
        let problem = screen.problem().unwrap().to_string();
        assert!(
            !problem.contains("gio"),
            "the system's words stay in the log: {problem}"
        );
        assert!(
            screen
                .activity()
                .latest(Level::Warn)
                .unwrap()
                .contains("gio")
        );

        let mut screen = Queue::new(Paths::new(dir.clone()));
        assert!(!screen.file_exists(&dir.join("gone.mkv").display().to_string()));
        assert!(screen.problem().is_some());

        let mut screen = Queue::new(Paths::new(dir.clone()));
        let settings = Settings {
            output_dir: dir.join("not yet").display().to_string(),
            ..Settings::default()
        };
        assert_eq!(screen.output_folder(&settings), None);
        assert!(screen.problem().is_some());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn an_invalid_url_is_rejected_without_touching_the_queue() {
        let dir = tempdir();
        let mut screen = Queue::new(Paths::new(dir.clone()));
        let _ = screen.update(Message::UrlInput("not a link".into()), &Settings::default());
        let _ = screen.update(Message::AddUrl, &Settings::default());
        assert!(screen.items.is_empty());
        assert!(screen.problem.is_some());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_duplicate_url_is_not_queued_twice() {
        let dir = tempdir();
        let mut screen = Queue::new(Paths::new(dir.clone()));
        let _ = screen.update(
            Message::UrlInput("https://example.com/video".into()),
            &Settings::default(),
        );
        let _ = screen.update(Message::AddUrl, &Settings::default());
        let _ = screen.update(
            Message::UrlInput("https://example.com/video".into()),
            &Settings::default(),
        );
        let _ = screen.update(Message::AddUrl, &Settings::default());
        assert_eq!(screen.items.len(), 1);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn metadata_and_a_thumbnail_fill_the_card_in_once_they_resolve() {
        let dir = tempdir();
        let mut screen = Queue::new(Paths::new(dir.clone()));
        let _ = screen.update(
            Message::UrlInput("https://example.com/video".into()),
            &Settings::default(),
        );
        let _ = screen.update(Message::AddUrl, &Settings::default());
        let id = screen.items[0].id;

        let meta = Metadata {
            title: "A video".into(),
            thumbnail_url: Some("https://example.com/thumb.jpg".into()),
            duration: Some(90.0),
            approx_size: Some(5_000_000),
            playlist: None,
            formats: Vec::new(),
        };
        let _ = screen.update(
            Message::MetadataFetched(id, 1, Ok(meta.clone())),
            &Settings::default(),
        );
        assert_eq!(screen.items[0].meta, MetaState::Ready(meta));

        let _ = screen.update(
            Message::ThumbnailFetched(id, Ok(vec![1, 2, 3])),
            &Settings::default(),
        );
        assert!(screen.items[0].thumbnail.is_some());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_failed_lookup_leaves_the_item_queued_with_a_plainer_card() {
        let dir = tempdir();
        let mut screen = Queue::new(Paths::new(dir.clone()));
        let _ = screen.update(
            Message::UrlInput("https://example.com/video".into()),
            &Settings::default(),
        );
        let _ = screen.update(Message::AddUrl, &Settings::default());
        let id = screen.items[0].id;

        let _ = screen.update(
            Message::MetadataFetched(id, 1, Err("network error".into())),
            &Settings::default(),
        );
        assert_eq!(
            screen.items[0].meta,
            MetaState::Failed("network error".into())
        );
        assert_eq!(
            screen.items[0].status,
            ItemStatus::Queued,
            "still queueable"
        );
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn removing_an_item_drops_it_from_the_queue() {
        let dir = tempdir();
        let mut screen = Queue::new(Paths::new(dir.clone()));
        let _ = screen.update(
            Message::UrlInput("https://example.com/a".into()),
            &Settings::default(),
        );
        let _ = screen.update(Message::AddUrl, &Settings::default());
        let _ = screen.update(
            Message::UrlInput("https://example.com/b".into()),
            &Settings::default(),
        );
        let _ = screen.update(Message::AddUrl, &Settings::default());
        let first_id = screen.items[0].id;

        let _ = screen.update(Message::RemoveItem(first_id), &Settings::default());
        assert_eq!(screen.items.len(), 1);
        assert_eq!(screen.items[0].url, "https://example.com/b");
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// Several links pasted at once used to become one "link" with spaces
    /// or line breaks inside, which yt-dlp then failed on.
    #[test]
    fn several_pasted_links_are_queued_one_by_one() {
        let dir = tempdir();
        let mut screen = Queue::new(Paths::new(dir.clone()));
        let _ = screen.update(
            Message::UrlInput(
                "https://example.com/a https://example.com/b\nhttps://example.com/c".into(),
            ),
            &Settings::default(),
        );
        let _ = screen.update(Message::AddUrl, &Settings::default());
        let urls: Vec<&str> = screen.items.iter().map(|i| i.url.as_str()).collect();
        assert_eq!(
            urls,
            [
                "https://example.com/a",
                "https://example.com/b",
                "https://example.com/c"
            ]
        );
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_duplicate_link_says_so_instead_of_vanishing() {
        let dir = tempdir();
        let mut screen = Queue::new(Paths::new(dir.clone()));
        for _ in 0..2 {
            let _ = screen.update(
                Message::UrlInput("https://example.com/video".into()),
                &Settings::default(),
            );
            let _ = screen.update(Message::AddUrl, &Settings::default());
        }
        assert_eq!(screen.items.len(), 1);
        assert!(
            screen
                .problem
                .as_deref()
                .is_some_and(|p| p.contains("already")),
            "{:?}",
            screen.problem
        );
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// A playlist reports one file per video. The first one used to mark
    /// the whole item Completed while the rest were still downloading.
    #[test]
    fn a_finished_file_does_not_complete_an_item_that_is_still_running() {
        let dir = tempdir();
        let mut screen = Queue::new(Paths::new(dir.clone()));
        let _ = screen.update(
            Message::UrlInput("https://example.com/list".into()),
            &Settings::default(),
        );
        let _ = screen.update(Message::AddUrl, &Settings::default());
        let _ = screen.update(Message::Start, &Settings::default());
        let _ = screen.update(
            Message::Report(Event::File("/v/1.mkv".into())),
            &Settings::default(),
        );
        assert!(
            matches!(screen.items[0].status, ItemStatus::Downloading(_)),
            "{:?}",
            screen.items[0].status
        );
        let _ = screen.update(
            Message::Report(Event::File("/v/2.mkv".into())),
            &Settings::default(),
        );
        let _ = screen.update(
            Message::Report(Event::Finished(Finish::Completed)),
            &Settings::default(),
        );
        assert_eq!(
            screen.items[0].status,
            ItemStatus::Completed {
                path: Some("/v/2.mkv".into())
            }
        );
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// The overall bar counts the running link's progress too, not only
    /// the links that are done; a link of unknown size counts as nothing
    /// until it ends.
    #[test]
    fn the_queue_bar_includes_the_running_download() {
        let dir = tempdir();
        let mut screen = Queue::new(Paths::new(dir.clone()));
        assert_eq!(queue_fraction(&screen.items), 0.0);
        for url in ["https://example.com/a", "https://example.com/b"] {
            let _ = screen.update(Message::UrlInput(url.into()), &Settings::default());
            let _ = screen.update(Message::AddUrl, &Settings::default());
        }
        screen.items[0].status = ItemStatus::Completed { path: None };
        screen.items[1].status = ItemStatus::Downloading(Progress {
            downloaded: 50,
            total: Some(100),
            ..Progress::default()
        });
        assert_eq!(queue_fraction(&screen.items), 0.75);
        screen.items[1].status = ItemStatus::Downloading(Progress {
            downloaded: 50,
            total: None,
            ..Progress::default()
        });
        assert_eq!(queue_fraction(&screen.items), 0.5);
        screen.items[1].status = ItemStatus::Failed("gone".into());
        assert_eq!(queue_fraction(&screen.items), 0.5);
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// Stopping one item keeps how far it was, goes on with the next link
    /// and doesn't come back to it until it is resumed.
    #[test]
    fn a_stopped_item_waits_while_the_queue_goes_on() {
        let dir = tempdir();
        let settings = Settings::default();
        let mut screen = Queue::new(Paths::new(dir.clone()));
        for url in ["https://example.com/a", "https://example.com/b"] {
            let _ = screen.update(Message::UrlInput(url.into()), &settings);
            let _ = screen.update(Message::AddUrl, &settings);
        }
        let (a, b) = (screen.items[0].id, screen.items[1].id);
        let _ = screen.update(Message::Start, &settings);
        let _ = screen.update(
            Message::Report(Event::Progress(Progress {
                downloaded: 78,
                total: Some(100),
                ..Progress::default()
            })),
            &settings,
        );
        // Only the running item can be stopped.
        let _ = screen.update(Message::StopItem(b), &settings);
        assert!(!screen.job.as_ref().unwrap().is_cancelled());
        let _ = screen.update(Message::StopItem(a), &settings);
        let cancelled = || Message::Report(Event::Finished(Finish::Cancelled));
        let _ = screen.update(cancelled(), &settings);
        assert_eq!(screen.current, Some(b));
        assert_eq!(screen.items[0].paused.unwrap().fraction(), Some(0.78));

        // Closed and opened again, it is still known to be half done.
        let mut again = Queue::new(Paths::new(dir.clone()));
        let _ = again.restore();
        assert_eq!(again.items[0].paused.unwrap().downloaded, 78);

        let completed = || Message::Report(Event::Finished(Finish::Completed));
        let _ = screen.update(completed(), &settings);
        assert!(!screen.running());
        let _ = screen.update(Message::ResumeItem(a), &settings);
        assert_eq!(screen.current, Some(a));
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// Choosing a browser on one card tries every link that needs a
    /// sign-in again, and leaves the others alone.
    #[test]
    fn cookies_chosen_on_a_card_reach_every_link_that_needs_them() {
        let dir = tempdir();
        let mut screen = Queue::new(Paths::new(dir.clone()));
        let reason = explain::explain("Sign in to confirm you're not a bot", false).unwrap();
        for url in ["a", "b", "c"] {
            let url = format!("https://example.com/{url}");
            let _ = screen.update(Message::UrlInput(url), &Settings::default());
            let _ = screen.update(Message::AddUrl, &Settings::default());
        }
        screen.items[0].status = ItemStatus::Failed(reason.clone());
        screen.items[1].meta = MetaState::Failed(reason);
        screen.items[2].status = ItemStatus::Failed("gone".into());
        // The profile saved for Chrome means nothing to Firefox.
        let chrome = Settings {
            cookies_browser: Browser::Chrome,
            cookies_profile: "Profile 2".into(),
            ..Settings::default()
        };
        let _ = screen.update(Message::UseCookies(Browser::Firefox), &chrome);
        for item in &screen.items[..2] {
            assert_eq!(item.settings.cookies_profile, "");
            assert_eq!(item.settings.cookies_browser, config::Browser::Firefox);
            assert_eq!(item.status, ItemStatus::Queued);
            assert_eq!(item.meta, MetaState::Fetching);
        }
        assert_eq!(screen.items[2].status, ItemStatus::Failed("gone".into()));
        assert_eq!(
            screen.items[2].settings.cookies_browser,
            config::Browser::None
        );

        // The lookup from before the choice ends late: it changes nothing.
        let id = screen.items[1].id;
        let late = Message::MetadataFetched(id, 1, Err("late".into()));
        let _ = screen.update(late, &chrome);
        assert_eq!(screen.items[1].meta, MetaState::Fetching);

        // Firefox can't be read: another one is offered, and it isn't kept.
        let reason = explain::explain("could not find firefox cookies database in 'x'", false);
        let failed = Message::MetadataFetched(id, 2, Err(reason.unwrap()));
        let _ = screen.update(failed, &chrome);
        assert!(screen.items[1].needs_cookies());
        assert_eq!(screen.take_working_cookies(), None);

        let _ = screen.update(Message::UseCookies(Browser::Edge), &chrome);
        let found = Message::MetadataFetched(id, 3, Ok(metadata()));
        let _ = screen.update(found, &chrome);
        assert_eq!(screen.take_working_cookies(), Some(Browser::Edge));
        assert_eq!(screen.take_working_cookies(), None);
        std::fs::remove_dir_all(dir).unwrap();
    }

    fn metadata() -> Metadata {
        Metadata {
            title: "A video".into(),
            thumbnail_url: None,
            duration: None,
            approx_size: None,
            playlist: None,
            formats: Vec::new(),
        }
    }

    fn two_links(dir: &Path) -> Queue {
        let mut screen = Queue::new(Paths::new(dir.to_path_buf()));
        for url in ["https://example.com/a", "https://example.com/b"] {
            let _ = screen.update(Message::UrlInput(url.into()), &Settings::default());
            let _ = screen.update(Message::AddUrl, &Settings::default());
        }
        screen
    }

    /// Saving a recording takes a while, and its row can still be clicked.
    /// However it ends, the queue the user stopped stays stopped.
    #[test]
    fn stopping_the_queue_wins_over_stopping_its_item() {
        let settings = Settings::default();
        for finish in [
            Finish::RecordingSaved,
            Finish::Failed("disk full".into()),
            Finish::Completed,
        ] {
            for item_first in [false, true] {
                let dir = tempdir();
                let mut screen = two_links(&dir);
                let a = screen.items[0].id;
                let _ = screen.update(Message::Start, &settings);
                let _ = screen.update(Message::Report(Event::Live), &settings);
                let mut clicks = [Message::Stop, Message::StopItem(a)];
                if item_first {
                    clicks.reverse();
                }
                for click in clicks {
                    let _ = screen.update(click, &settings);
                    assert!(screen.stopping());
                }
                let ended = Message::Report(Event::Finished(finish.clone()));
                let _ = screen.update(ended, &settings);
                assert!(!screen.running() && !screen.stopping(), "{finish:?}");
                std::fs::remove_dir_all(dir).unwrap();
            }
        }
    }

    #[test]
    fn progress_survives_a_stop_before_yt_dlp_reports_any() {
        let dir = tempdir();
        let settings = Settings::default();
        let mut screen = two_links(&dir);
        let a = screen.items[0].id;
        let progress = |downloaded, done| {
            Message::Report(Event::Progress(Progress {
                downloaded,
                total: Some(100),
                done,
                ..Progress::default()
            }))
        };
        let cancelled = || Message::Report(Event::Finished(Finish::Cancelled));
        let _ = screen.update(Message::Start, &settings);
        let _ = screen.update(progress(78, false), &settings);
        let _ = screen.update(Message::Stop, &settings);
        let _ = screen.update(cancelled(), &settings);

        let _ = screen.update(Message::ResumeItem(a), &settings);
        assert!((screen.fraction() - 0.39).abs() < 0.001);
        let _ = screen.update(Message::Stop, &settings);
        let _ = screen.update(cancelled(), &settings);
        assert_eq!(screen.items[0].paused.unwrap().fraction(), Some(0.78));

        // 10% of the sound, with the picture complete, isn't 10% of it.
        let _ = screen.update(Message::ResumeItem(a), &settings);
        let _ = screen.update(progress(100, true), &settings);
        let _ = screen.update(progress(10, false), &settings);
        let _ = screen.update(Message::Stop, &settings);
        let _ = screen.update(cancelled(), &settings);
        assert_eq!(screen.items[0].paused.unwrap().fraction(), None);

        // Another quality is another file.
        let _ = screen.update(Message::ItemQuality(a, Quality::P480), &settings);
        assert_eq!(screen.items[0].paused, None);
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// Once yt-dlp says the download is live, Stop becomes "Stop and
    /// save"; the saved recording completes the item and ends the run
    /// instead of starting the next link.
    #[test]
    fn a_stopped_live_recording_completes_its_item_and_ends_the_run() {
        let dir = tempdir();
        let mut screen = Queue::new(Paths::new(dir.clone()));
        let settings = Settings::default();
        for url in ["https://example.com/live", "https://example.com/next"] {
            let _ = screen.update(Message::UrlInput(url.into()), &settings);
            let _ = screen.update(Message::AddUrl, &settings);
        }
        let _ = screen.update(Message::Start, &settings);
        assert!(!screen.recording);
        let _ = screen.update(Message::Report(Event::Live), &settings);
        assert!(screen.recording);

        let _ = screen.update(Message::Stop, &settings);
        assert!(screen.job.as_ref().unwrap().is_cancelled());
        let _ = screen.update(
            Message::Report(Event::File("/v/Live.mkv".into())),
            &settings,
        );
        let _ = screen.update(
            Message::Report(Event::Finished(Finish::RecordingSaved)),
            &settings,
        );
        assert_eq!(
            screen.items[0].status,
            ItemStatus::Completed {
                path: Some("/v/Live.mkv".into())
            }
        );
        assert!(!screen.recording && !screen.running());
        assert_eq!(screen.items[1].status, ItemStatus::Queued);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn an_item_that_already_ran_keeps_the_choices_it_ran_with() {
        let dir = tempdir();
        let mut screen = Queue::new(Paths::new(dir.clone()));
        let _ = screen.update(
            Message::UrlInput("https://example.com/a".into()),
            &Settings::default(),
        );
        let _ = screen.update(Message::AddUrl, &Settings::default());
        screen.items[0].status = ItemStatus::Completed { path: None };
        let id = screen.items[0].id;
        let _ = screen.update(Message::ItemKind(id, Kind::AudioOnly), &Settings::default());
        assert_eq!(screen.item_kind(0), Kind::VideoAudio);
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// The Settings page says its values apply to links queued from then
    /// on. They used to be read when the item's turn came instead, so a
    /// change made while the queue waited rewrote items already in it.
    /// Checked black box: a stand-in yt-dlp records the argv it was given.
    #[test]
    fn a_queued_link_keeps_the_settings_it_was_queued_with() {
        let _guard = crate::testing::exec_guard();
        let dir = tempdir();
        let paths = Paths::new(dir.clone());
        let argv = dir.join("argv");
        crate::testing::stand_in(&paths, "yt-dlp", &format!("args-to {}", argv.display()));

        let mut screen = Queue::new(paths);
        let queued_with = Settings::default();
        let _ = screen.update(
            Message::UrlInput("https://example.com/a".into()),
            &queued_with,
        );
        let _ = screen.update(Message::AddUrl, &queued_with);
        // Changed on the Settings page after the link was queued.
        let changed = Settings {
            sponsor: crate::config::Sponsor::Mark,
            ..Settings::default()
        };
        // The run itself is the task's work.
        screen
            .update(Message::Start, &changed)
            .run(Arc::new(|_| {}));
        let mut recorded = String::new();
        for _ in 0..100 {
            recorded = std::fs::read_to_string(&argv).unwrap_or_default();
            if recorded.contains("\n--\n") {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        assert!(
            recorded.contains("\n--\n"),
            "yt-dlp never ran: {recorded:?}"
        );
        assert!(
            !recorded.contains("--sponsorblock-mark"),
            "a setting changed after queueing leaked into the item"
        );
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn per_item_kind_and_quality_can_be_changed_independently() {
        let dir = tempdir();
        let mut screen = Queue::new(Paths::new(dir.clone()));
        let _ = screen.update(
            Message::UrlInput("https://example.com/a".into()),
            &Settings::default(),
        );
        let _ = screen.update(Message::AddUrl, &Settings::default());
        let _ = screen.update(
            Message::UrlInput("https://example.com/b".into()),
            &Settings::default(),
        );
        let _ = screen.update(Message::AddUrl, &Settings::default());
        let a = screen.items[0].id;

        let _ = screen.update(Message::ItemKind(a, Kind::AudioOnly), &Settings::default());
        let _ = screen.update(Message::ItemQuality(a, Quality::P720), &Settings::default());
        assert_eq!(screen.items[0].settings.kind, Kind::AudioOnly);
        assert_eq!(screen.items[0].settings.quality, Quality::P720);
        // The other item is untouched.
        assert_eq!(screen.items[1].settings.kind, Kind::VideoAudio);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
