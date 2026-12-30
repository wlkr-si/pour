use crate::{
    Pour, TABS,
    brand::*,
    library, share,
    studio::Studio,
    view::{button, link},
};
use rune::{AppHandle, El, MenuItem, Tx, col, row};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    io::{BufRead, BufReader, Write},
    os::unix::{
        fs::PermissionsExt,
        net::{UnixListener, UnixStream},
        process::CommandExt,
    },
    path::{Path, PathBuf},
    process::{ChildStdin, Command, Stdio},
    sync::mpsc,
    time::Duration,
};

const STUDIO: &str = "https://wlkr.si";
const UNSUPPORTED: &str = "Updates work in the installed Mac app.";

#[derive(Clone, Default, Deserialize, Serialize)]
#[serde(default)]
struct Outcome {
    state: String,
    from: String,
    to: String,
    message: String,
    kept: String,
    restart: Vec<String>,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(default)]
struct Status {
    version: String,
    method: String,
    automatic: bool,
    phase: String,
    note: String,
    action: String,
    menu: String,
    available: String,
    sha256: String,
    message: String,
    command: String,
    notes_url: String,
    outcome: Outcome,
}

impl Default for Status {
    fn default() -> Self {
        let version = env!("CARGO_PKG_VERSION").to_owned();
        Self {
            note: version.clone(),
            version,
            method: "unknown".into(),
            automatic: false,
            phase: "idle".into(),
            action: String::new(),
            menu: "Check for Updates…".into(),
            available: String::new(),
            sha256: String::new(),
            message: String::new(),
            command: String::new(),
            notes_url: String::new(),
            outcome: Outcome::default(),
        }
    }
}

#[derive(Default)]
pub struct Updates {
    status: Status,
    helper: Option<PathBuf>,
    input: Option<ChildStdin>,
    child: Option<u32>,
    run: u64,
    manual: bool,
    cancelled: bool,
    restart: Option<bool>,
    retry_at: i64,
    leaving: bool,
    offer: Option<Status>,
    menu: String,
    live: bool,
}

fn helper() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?.canonicalize().ok()?;
    let dir = exe.parent()?;
    let path = if dir.ends_with("Contents/MacOS") { dir.parent()?.join("Helpers/pour-update") } else { dir.join("pour-update") };
    path.is_file().then_some(path)
}

fn answer(stream: UnixStream, handle: &AppHandle<Pour>) -> Option<()> {
    stream.set_read_timeout(Some(Duration::from_secs(3))).ok()?;
    let mut line = String::new();
    BufReader::new(stream.try_clone().ok()?).read_line(&mut line).ok()?;
    let request: Value = serde_json::from_str(&line).ok()?;
    let (send, receive) = mpsc::channel();
    handle.update(move |s, tx| {
        let _ = send.send(s.update_request(request["op"].as_str().unwrap_or_default(), request["value"] == true, tx));
    });
    let mut stream = stream;
    writeln!(stream, "{}", receive.recv_timeout(Duration::from_secs(15)).ok()?).ok()
}

fn listen(run: &Path, handle: AppHandle<Pour>) {
    let path = run.join("update.sock");
    if UnixStream::connect(&path).is_ok() {
        return;
    }
    let _ = std::fs::remove_file(&path);
    let Ok(listener) = UnixListener::bind(&path) else { return };
    let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600));
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let handle = handle.clone();
            std::thread::spawn(move || answer(stream, &handle));
        }
    });
}

impl Pour {
    pub fn start_updates(&mut self, live: bool) {
        self.updates.helper = if self.scene { None } else { helper() };
        self.updates.live = live;
        if self.updates.helper.is_some() {
            self.run_updater(&["status"], false);
        }
        if live {
            listen(&library::root(&self.socket).join("run"), self.handle.clone());
            let handle = self.handle.clone();
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_secs(10));
                loop {
                    handle.update(|s, _| {
                        if s.updates.status.automatic && s.updates.child.is_none() && matches!(s.updates.phase(), "idle" | "current" | "error") {
                            s.run_updater(&["check"], false);
                        }
                    });
                    std::thread::sleep(Duration::from_secs(3600));
                }
            });
        }
    }

    fn run_updater(&mut self, args: &[&str], manual: bool) {
        let Some(helper) = &self.updates.helper else {
            self.updates.status.phase = "error".into();
            self.updates.status.message = UNSUPPORTED.into();
            return;
        };
        self.updates.run += 1;
        self.updates.manual = manual;
        self.updates.cancelled = false;
        self.updates.restart = None;
        let run = self.updates.run;
        let child = Command::new(helper)
            .args(args)
            .env("POUR_HOME", library::root(&self.socket))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .process_group(0)
            .spawn();
        let Ok(mut child) = child else {
            self.updates.fail("Couldn’t start the updater. Reinstall Pour and try again.");
            return;
        };
        self.updates.input = child.stdin.take();
        self.updates.child = Some(child.id());
        let output = child.stdout.take();
        let handle = self.handle.clone();
        std::thread::spawn(move || {
            for line in output.map(BufReader::new).into_iter().flat_map(BufRead::lines).map_while(Result::ok) {
                let Ok(status) = serde_json::from_str::<Status>(&line) else { continue };
                handle.update(move |s, tx| s.update_event(run, status, tx));
            }
            let _ = child.wait();
            handle.update(move |s, tx| {
                if s.updates.run != run {
                    return;
                }
                s.updates.child = None;
                s.updates.input = None;
                if s.updates.leaving {
                    return;
                }
                if matches!(s.updates.phase(), "checking" | "downloading" | "ready" | "waiting" | "applying") {
                    s.updates.fail("The updater stopped. Try again.");
                }
                tx.instant();
            });
        });
    }

    fn update_event(&mut self, run: u64, status: Status, tx: &mut Tx) {
        let u = &mut self.updates;
        if u.run != run {
            return;
        }
        tx.instant();
        u.menu.clear();
        if u.cancelled {
            match status.phase.as_str() {
                "ready" => u.send(&json!({"op": "cancel"})),
                "available" | "error" => u.restore_offer(),
                _ => {}
            }
            return;
        }
        match status.phase.as_str() {
            "error" if !u.manual => {}
            "applied" => {
                u.leaving = true;
                u.status = status;
                tx.wake_at_unix(tx.unix_ms() + 1);
            }
            "waiting" => {
                u.status = status;
                u.retry_at = tx.unix_ms() + 2000;
                tx.wake_at_unix(u.retry_at);
            }
            _ => {
                if status.phase == "available" {
                    u.offer = Some(status.clone());
                }
                u.status = status;
            }
        }
    }

    fn settled(&self) -> bool {
        !self.busy
            && self.transfer.is_none()
            && self.completed.is_none()
            && self.saving_pin.is_none()
            && self.dialog.is_none()
            && self.web_import.is_none()
            && self.intake.is_none()
            && self.caption.is_none()
            && self.editor.is_none()
            && self.brief.is_none()
            && self.share.is_none()
            && self.bulk.is_none()
            && self.audit.is_none()
            && self.pictures.flows.review.is_none()
            && matches!(self.studio, None | Some(Studio::Updates | Studio::Health(_) | Studio::Activity(_)))
    }

    pub fn poll_updates(&mut self, tx: &mut Tx) -> bool {
        self.sync_update_menu();
        if self.updates.leaving {
            if self.settled() {
                tx.quit();
            } else {
                tx.wake_at_unix(tx.unix_ms() + 500);
            }
            return false;
        }
        let Some(front) = self.updates.restart else { return false };
        if self.updates.phase() != "waiting" {
            return false;
        }
        let now = tx.unix_ms();
        if now < self.updates.retry_at {
            tx.wake_at_unix(self.updates.retry_at);
            return false;
        }
        if !self.settled() {
            self.updates.retry_at = now + 1000;
            tx.wake_at_unix(self.updates.retry_at);
            let changed = self.updates.status.message != "Finish what’s open in Pour to continue.";
            self.updates.status.message = "Finish what’s open in Pour to continue.".into();
            return changed;
        }
        self.updates.status.phase = "applying".into();
        self.updates.status.message.clear();
        self.updates.send(&json!({"op": "apply", "pid": std::process::id(), "page": TABS[self.page].to_lowercase(), "front": front, "healthy": self.startup_error.is_none()}));
        tx.instant();
        true
    }

    fn sync_update_menu(&mut self) {
        if !self.updates.live || self.updates.menu == self.updates.menu_title() {
            return;
        }
        let title = self.updates.menu_title();
        let item = MenuItem::new(title.clone(), Self::open_updates_menu)
            .id("check-for-updates")
            .after("orderFrontStandardAboutPanel:")
            .enabled(!matches!(self.updates.phase(), "checking" | "applying"));
        let _ = self.handle.set_menu([item]);
        self.updates.menu = title;
    }

    fn open_updates_menu(&mut self, tx: &mut Tx) {
        if matches!(self.studio, None | Some(Studio::Health(_) | Studio::Activity(_))) {
            self.open_updates("btn-command");
        }
        if matches!(self.updates.phase(), "idle" | "current" | "error" | "notify") {
            self.check_updates();
        }
        tx.instant();
    }

    pub fn open_updates(&mut self, trigger: &str) {
        self.start_studio(trigger, Studio::Updates);
    }

    pub fn check_updates(&mut self) {
        if self.updates.child.is_some() && self.updates.manual {
            return;
        }
        if self.updates.helper.is_some() {
            self.updates.status.phase = "checking".into();
            self.updates.status.note = "Checking…".into();
            self.updates.status.message.clear();
        }
        self.run_updater(&["check"], true);
    }

    fn stage_update(&mut self) {
        if self.updates.phase() != "available" {
            return;
        }
        let (version, digest) = (self.updates.status.available.clone(), self.updates.status.sha256.clone());
        self.updates.status.phase = "downloading".into();
        self.updates.status.note = "Downloading…".into();
        self.updates.status.message.clear();
        self.run_updater(&["stage", &version, &digest], true);
    }

    fn restart_update(&mut self, front: bool, tx: &mut Tx) {
        if self.updates.phase() != "ready" {
            return;
        }
        self.updates.restart = Some(front);
        self.updates.retry_at = 0;
        self.updates.status.phase = "waiting".into();
        tx.instant();
        let handle = self.handle.clone();
        std::thread::spawn(move || {
            loop {
                let (send, receive) = mpsc::channel();
                handle.update(move |s, tx| {
                    s.poll_updates(tx);
                    let _ = send.send(s.updates.restart.is_some() || s.updates.leaving);
                });
                if receive.recv_timeout(Duration::from_secs(30)) != Ok(true) {
                    return;
                }
                std::thread::sleep(Duration::from_millis(500));
            }
        });
    }

    fn cancel_update(&mut self) {
        match self.updates.phase() {
            "downloading" => {
                self.updates.cancelled = true;
                self.updates.status.note = "Cancelling…".into();
                if let Some(pid) = self.updates.child {
                    let _ = Command::new("/usr/bin/pkill").args(["-TERM", "-P", &pid.to_string()]).status();
                }
            }
            "ready" | "waiting" => {
                self.updates.cancelled = true;
                self.updates.restart = None;
                self.updates.send(&json!({"op": "cancel"}));
            }
            _ => {}
        }
    }

    fn set_automatic(&mut self, on: bool) {
        if self.updates.child.is_some() || self.updates.helper.is_none() {
            return;
        }
        let mut status = self.updates.status.clone();
        status.automatic = on;
        self.updates.status = status;
        let Some(helper) = self.updates.helper.clone() else { return };
        let (root, handle) = (library::root(&self.socket), self.handle.clone());
        std::thread::spawn(move || {
            let saved = Command::new(helper)
                .args(["auto", if on { "on" } else { "off" }])
                .env("POUR_HOME", root)
                .stdin(Stdio::null())
                .stderr(Stdio::null())
                .output()
                .is_ok_and(|out| out.status.success());
            if !saved {
                handle.update(move |s, tx| {
                    s.updates.status.automatic = !on;
                    s.updates.status.message = "Couldn’t save the setting.".into();
                    tx.instant();
                });
            }
        });
    }

    fn update_request(&mut self, op: &str, value: bool, tx: &mut Tx) -> Value {
        match op {
            "check" if !matches!(self.updates.phase(), "downloading" | "ready" | "waiting" | "applying") => self.check_updates(),
            "install" => self.stage_update(),
            "restart" => self.restart_update(false, tx),
            "cancel" => self.cancel_update(),
            "auto" => self.set_automatic(value),
            _ => {}
        }
        tx.instant();
        let mut reply = serde_json::to_value(&self.updates.status).unwrap_or_default();
        reply["note"] = self.updates.note().into();
        reply["version"] = env!("CARGO_PKG_VERSION").into();
        reply["ready"] = self.startup_error.is_none().into();
        reply["window"] = true.into();
        reply["pid"] = std::process::id().into();
        reply
    }
}

impl Updates {
    pub fn phase(&self) -> &str {
        &self.status.phase
    }

    pub fn applying(&self) -> bool {
        self.leaving || self.phase() == "applying"
    }

    pub fn note(&self) -> &str {
        match self.phase() {
            "waiting" => "Waiting to restart…",
            "applying" => "Restarting…",
            _ => &self.status.note,
        }
    }

    fn menu_title(&self) -> String {
        match self.phase() {
            "checking" => "Checking for Updates…".into(),
            "downloading" => "Downloading Update…".into(),
            "waiting" | "applying" => "Restarting to Update…".into(),
            _ => self.status.menu.clone(),
        }
    }

    fn fail(&mut self, message: &str) {
        self.status.phase = "error".into();
        self.status.note = "Update stopped".into();
        self.status.action = "Retry".into();
        self.status.message = message.into();
        self.restart = None;
    }

    fn restore_offer(&mut self) {
        if let Some(offer) = &self.offer {
            self.status = offer.clone();
        }
        self.cancelled = false;
        self.restart = None;
    }

    fn send(&mut self, request: &Value) {
        let sent = self.input.as_mut().is_some_and(|input| writeln!(input, "{request}").is_ok());
        if !sent {
            self.fail("The updater stopped. Try again.");
        }
    }
}

pub fn version(s: &Pour, k: Theme, wide: bool) -> El {
    let u = &s.updates;
    let direct = matches!(u.phase(), "idle" | "current" | "error");
    let note = u.note().to_owned();
    let short = match u.phase() {
        _ if wide => note.clone(),
        "available" | "notify" => "Update".into(),
        "ready" => "Restart".into(),
        "checking" | "downloading" | "waiting" | "applying" => "Updating…".into(),
        _ => u.status.version.clone(),
    };
    crate::view::action("btn-version", format!("Pour {note} · Check for updates"), move |s, _| {
        if direct {
            s.check_updates();
        }
        if !direct || s.updates.phase() == "error" {
            s.open_updates("btn-version");
        }
    })
    .h(36.)
    .hover_group()
    .help("Check for updates")
    .disabled(u.phase() == "checking")
    .child(
        label(short, "caption", if matches!(u.phase(), "available" | "ready" | "notify") { k.ink } else { k.soft }).group_color(k.ink).a11y_hidden(),
    )
}

pub fn view(s: &Pour, k: Theme, now: i64) -> El {
    let u = &s.updates;
    let st = &u.status;
    let phase = u.phase();
    let title = match phase {
        "checking" => "Checking…".into(),
        "current" => "Up to date".into(),
        "available" | "notify" => format!("Pour {} is available", st.available),
        "downloading" => format!("Downloading Pour {}", st.available),
        "ready" => format!("Pour {} is ready", st.available),
        "waiting" => "Waiting to restart".into(),
        "applying" | "applied" => format!("Installing Pour {}", st.available),
        "error" => "Couldn’t update".into(),
        _ => format!("Pour {}", st.version),
    };
    let mut head = col().gap(8.).child(label(title, "title", k.ink).key("update-title").role("status").max_w(344.).wrap());
    if phase != "idle" {
        head = head.child(label(format!("Installed  ·  {}", st.version), "body", k.soft).key("app-version"));
    }
    let message = if st.message.is_empty() && matches!(phase, "idle" | "available" | "current") { &st.outcome.message } else { &st.message };
    if !message.is_empty() {
        let danger = phase == "error" || matches!(st.outcome.state.as_str(), "restored" | "recovery" | "failed") && st.message.is_empty();
        head = head.child(label(message, "body", if danger { k.danger } else { k.ink }).key("update-message").role("status").max_w(344.).wrap());
    }
    if !st.outcome.kept.is_empty() {
        head = head.child(label(&st.outcome.kept, "code", k.soft).key("update-kept").max_w(344.).wrap());
    }
    let mut body = col().w_full().gap(24.).pt(8.).child(head);
    let mut actions = col().w_full().gap(8.);
    match phase {
        "available" => actions = actions.child(button(k, "update-install", "Update", true, |s, _| s.stage_update())),
        "ready" => {
            actions = actions
                .child(button(k, "update-restart", "Restart Pour", true, |s, tx| s.restart_update(true, tx)))
                .child(button(k, "update-cancel", "Cancel", false, |s, _| s.cancel_update()).border(1., k.strong));
        }
        "downloading" | "waiting" => {
            actions = actions.child(
                button(k, "update-cancel", if u.cancelled { "Cancelling…" } else { "Cancel" }, false, |s, _| s.cancel_update())
                    .border(1., k.strong)
                    .disabled(u.cancelled),
            );
        }
        "notify" if !st.command.is_empty() => {
            let line = label(&st.command, "code", k.ink).wrap().min_w(0.).grow(1.);
            actions = actions.child(share::copy_row(s, k, now, "update-copy", "Copy update command", st.command.clone(), line));
        }
        "notify" => {
            let url = st.notes_url.clone();
            actions = actions.child(button(k, "update-release", "View release", true, move |s, tx| s.visit(&url, tx)));
        }
        "applying" | "applied" => {}
        _ => {
            let name = if phase == "error" { "Try again" } else { "Check for updates" };
            actions = actions.child(button(k, "update-check", name, true, |s, _| s.check_updates()).disabled(phase == "checking"));
        }
    }
    body = body.child(actions);
    if !st.outcome.restart.is_empty() && matches!(phase, "idle" | "current") {
        body =
            body.child(label(format!("Still using {}  ·  {}", st.outcome.from, st.outcome.restart.join(", ")), "caption", k.soft).max_w(344.).wrap());
    }
    if u.helper.is_some() {
        let on = st.automatic;
        body = body.child(
            row().w_full().center_y().justify_between().child(label("Check automatically", "body", k.soft)).child(
                link(k, "update-auto", if on { "On" } else { "Off" }, on, move |s, _| s.set_automatic(!on))
                    .role("switch")
                    .checked(on)
                    .label("Check automatically")
                    .disabled(u.child.is_some()),
            ),
        );
    }
    let mut links = row().w_full().center_y().justify_between();
    if st.notes_url.is_empty() || phase == "notify" && st.command.is_empty() {
        links = links.child(link(k, "update-notes", "Release notes", true, |s, tx| s.visit("https://github.com/wlkr-si/pour/releases", tx)));
    } else {
        let url = st.notes_url.clone();
        links = links.child(link(k, "update-notes", &format!("What’s new in {}", st.available), true, move |s, tx| s.visit(&url, tx)));
    }
    body.child(links.child(link(k, "update-studio", "WLKR.SI ↗", false, |s, tx| s.visit(STUDIO, tx))))
}

pub fn installing(s: &Pour, k: Theme) -> El {
    rune::el().absolute(0., 0.).w_full().h_full().fill(k.scrim).center().child(
        row()
            .key("update-installing")
            .role("dialog")
            .label("Installing the update")
            .modal_tx(true, |_: &mut Pour, _| {})
            .h(64.)
            .px(24.)
            .center_y()
            .radius(shared("radius", "panel"))
            .fill(k.raised)
            .border(1., k.strong)
            .child(label(format!("Restarting with Pour {}…", s.updates.status.available), "heading", k.ink)),
    )
}

impl Pour {
    fn visit(&mut self, url: &str, tx: &mut Tx) {
        if tx.open_url(url).is_err() {
            self.updates.status.message = "Couldn’t open your browser.".into();
        }
    }
}
