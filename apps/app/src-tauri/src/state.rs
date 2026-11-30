//! What the app keeps while it runs: the data folder, the database, and
//! where sharing stands for each of the app's sticks (ADR 0009).

use ourstick_core::disk::turns::{DiskTurns, SystemTimer};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use anyhow::{Context, Result};
use ourstick_core::device;
use ourstick_core::sender_files::SenderFiles;
use ourstick_core::{OwnedStick, StickId, StickKind, Store};

use crate::serving::Serving;

/// Where sharing one stick stands.
pub enum Sharing {
    /// Not shared: the user stopped it, or it was never started.
    Off,
    Starting,
    On(Serving),
    /// Could not start; the message says why.
    Failed(String),
    /// Being renamed, given a new link or removed: nothing starts it
    /// meanwhile. Says what is happening.
    Busy(&'static str),
}

impl Sharing {
    /// Whether it serves, or is about to.
    pub fn is_on(&self) -> bool {
        matches!(self, Self::On(_) | Self::Starting)
    }
}

/// The data folder and database (shared with the CLI on this device), and
/// the running shares, by stick.
pub struct AppState {
    pub data_dir: PathBuf,
    pub store: Arc<dyn Store>,
    pub sticks: tokio::sync::Mutex<HashMap<StickId, Sharing>>,
    /// The disks every shared stick reads, with their turns (ADR 0013).
    pub disks: Arc<DiskTurns>,
    /// Through what the files a stick sends are read (ADR 0029).
    pub files: Arc<dyn SenderFiles>,
    /// The Local Network step was shown in this run (ADR 0020), remembered
    /// in the store once the device exists.
    pub local_network_explained: std::sync::atomic::AtomicBool,
    /// The start waits for the keys' move (ADR 0021): its step comes first.
    pub keys_wait: std::sync::atomic::AtomicBool,
    /// This run began with the keys already in the data protection keychain:
    /// only then may the login keychain's old copies go (ADR 0021).
    pub started_moved: bool,
    /// Open once nothing waits for that step: every endpoint the app binds
    /// waits for it (`local_network::may_bind`), the one place that decides.
    pub network_open: tokio::sync::watch::Sender<bool>,
}

/// A phone's data folder (ADR 0027 §5): the app's private files, never
/// shared with another app; Android's `filesDir`, iOS's Application Support.
#[cfg(mobile)]
pub fn phone_data_dir(app: &tauri::AppHandle) -> Result<PathBuf> {
    use tauri::Manager;
    let dir = app.path().app_data_dir()?;
    // Tauri gives Android's whole app folder (`dataDir`), which also holds
    // the WebView's and the system's own folders.
    #[cfg(target_os = "android")]
    let dir = dir.join("files");
    Ok(dir)
}

impl AppState {
    /// The state in `data_dir`: a desktop's from `device::data_dir()`, a
    /// phone's the app's own private folder ([`phone_data_dir`]).
    #[cfg(not(target_os = "android"))]
    pub fn open(data_dir: PathBuf) -> Result<Self> {
        Self::open_with(data_dir, Arc::new(ourstick_core::sender_files::LocalFiles))
    }

    /// [`AppState::open`], the files a stick sends read through `files`
    /// (a phone's, ADR 0029).
    pub fn open_with(data_dir: PathBuf, files: Arc<dyn SenderFiles>) -> Result<Self> {
        let store = device::open_store(&data_dir)?;
        let open = !crate::local_network::step_due(store.as_ref());
        let started_moved = store.device()?.is_some_and(|device| {
            device.secret_backend == ourstick_core::store::SecretBackend::ProtectedKeychain
        });
        Ok(Self {
            data_dir,
            store,
            sticks: tokio::sync::Mutex::new(HashMap::new()),
            disks: Arc::new(DiskTurns::new(Arc::new(SystemTimer::default()))),
            files,
            local_network_explained: std::sync::atomic::AtomicBool::new(false),
            keys_wait: std::sync::atomic::AtomicBool::new(false),
            started_moved,
            network_open: tokio::sync::watch::Sender::new(open),
        })
    }

    /// The app's sticks, oldest first.
    pub fn app_sticks(&self) -> Result<Vec<OwnedStick>> {
        app_sticks(self.store.as_ref())
    }

    /// [`AppState::app_sticks`] off the async runtime (CLAUDE.md rule 7).
    pub async fn sticks_now(&self) -> Result<Vec<OwnedStick>> {
        let store = self.store.clone();
        tauri::async_runtime::spawn_blocking(move || app_sticks(store.as_ref())).await?
    }

    /// [`AppState::app_stick`] off the async runtime (CLAUDE.md rule 7).
    pub async fn stick_now(&self, id: &StickId) -> Result<OwnedStick> {
        let store = self.store.clone();
        let id = *id;
        tauri::async_runtime::spawn_blocking(move || {
            store
                .owned_stick(&id)?
                .filter(|stick| stick.kind == StickKind::App)
                .context("that stick is not on this device any more")
        })
        .await?
    }

    /// Records whether the user wants `id` shared, off the async runtime.
    pub async fn set_sharing_wanted(&self, id: &StickId, wanted: bool) -> Result<()> {
        let store = self.store.clone();
        let id = *id;
        tauri::async_runtime::spawn_blocking(move || Ok(store.set_sharing_wanted(&id, wanted)?))
            .await?
    }

    /// The app's stick `id`.
    pub fn app_stick(&self, id: &StickId) -> Result<OwnedStick> {
        self.store
            .owned_stick(id)?
            .filter(|stick| stick.kind == StickKind::App)
            .context("that stick is not on this device any more")
    }
}

/// The app's sticks (`StickKind::App`), oldest first: the one place that
/// says which sticks are the app's.
pub fn app_sticks(store: &dyn Store) -> Result<Vec<OwnedStick>> {
    Ok(store
        .owned_sticks()?
        .into_iter()
        .filter(|stick| stick.kind == StickKind::App)
        .collect())
}

/// A stick id as the UI passes it (64 hex digits).
pub fn stick_id(hex: &str) -> Result<StickId, String> {
    let not_one = || "not a stick id".to_owned();
    // Hex digits only: a `+` would pass `from_str_radix`, giving one id a
    // second spelling.
    if hex.len() != 64 || !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(not_one());
    }
    let mut bytes = [0u8; 32];
    for (byte, pair) in bytes.iter_mut().zip(hex.as_bytes().chunks(2)) {
        let pair = std::str::from_utf8(pair).map_err(|_| not_one())?;
        *byte = u8::from_str_radix(pair, 16).map_err(|_| not_one())?;
    }
    StickId::from_bytes(&bytes).map_err(|_| not_one())
}

/// A stick id as the UI gets it.
pub fn stick_hex(id: &StickId) -> String {
    id.to_bytes()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// Opens and manages the app's state at start (see the desktop's case
/// below for when).
pub fn open_at_start(app: &mut tauri::App) -> Result<()> {
    use tauri::Manager;

    // A desktop's state, opened only once this start is the one
    // that runs (a second start hands over and exits before it, and
    // never opens nor migrates the database of the running one).
    // Before the window can call a command: the event loop has not
    // started yet.
    #[cfg(desktop)]
    match ourstick_core::device::data_dir()
        .map_err(anyhow::Error::from)
        .and_then(AppState::open)
    {
        Ok(state) => {
            app.manage(state);
        }
        Err(error) => {
            // Nothing can work without the data folder; say why and stop.
            eprintln!("OurStick cannot start: {error:#}");
            std::process::exit(1);
        }
    }
    #[cfg(target_os = "ios")]
    {
        let data_dir = phone_data_dir(app.handle())?;
        // Before the database is made: what an earlier install left
        // in the keychain belongs to no stick (ADR 0027 §4).
        let forgotten = ourstick_core::device::forget_keys_of_an_earlier_install(&data_dir)?;
        if forgotten > 0 {
            tracing::info!(forgotten, "keys an earlier install left were deleted");
        }
        app.manage(AppState::open(data_dir)?);
    }
    // What the user chooses to send is read through Android (ADR
    // 0029), once the window can call into it.
    #[cfg(target_os = "android")]
    {
        let documents = std::sync::Arc::new(crate::documents::DocumentFiles::default());
        let data_dir = phone_data_dir(app.handle())?;
        app.manage(AppState::open_with(data_dir, documents.clone())?);
        match app.get_webview_window("main") {
            Some(window) => crate::documents::start(&window, documents)?,
            None => tracing::warn!("no window: chosen files cannot be read"),
        }
        let handle = app.handle().clone();
        let store = app.state::<AppState>().store.clone();
        tauri::async_runtime::spawn_blocking(move || {
            if let Err(error) = crate::phone::tidy_grants(&handle, store.as_ref()) {
                tracing::warn!(error = %format!("{error:#}"), "read grants were not tidied");
            }
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stick_id_goes_to_the_ui_and_back() {
        let id = ourstick_core::StickSigningKey::from_bytes(&[7; 32]).stick_id();
        assert_eq!(stick_id(&stick_hex(&id)), Ok(id));
        assert_eq!(stick_id(&stick_hex(&id).to_uppercase()), Ok(id));
        assert!(stick_id("zz").is_err());
        let signed = format!("+{}", &stick_hex(&id)[1..]);
        assert!(stick_id(&signed).is_err());
        assert!(stick_id(&"ab".repeat(31)).is_err());
    }
}
