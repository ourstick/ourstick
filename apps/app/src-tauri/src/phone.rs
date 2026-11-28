//! What the app needs from the phone that Rust cannot reach, through the
//! app's own plugin (ADR 0027): `PhonePlugin.kt` on Android,
//! `PhonePlugin.swift` on iOS. Both: the sharing links opened from other
//! apps, the screen kept on while a download runs, and a received folder
//! opened in Files. Android only: choosing what to send, its read grants,
//! the link out and sending in the background (ADR 0029).

use std::sync::Mutex;

#[cfg(target_os = "android")]
use tauri::ipc::Channel;
use tauri::plugin::{PluginHandle, TauriPlugin};
use tauri::{AppHandle, Manager, Runtime};

/// The plugin, how many hold the screen on, and how many keep sending in
/// the background.
struct Phone<R: Runtime> {
    plugin: PluginHandle<R>,
    screen_holders: Mutex<usize>,
    #[cfg_attr(not(target_os = "android"), allow(dead_code))]
    sending_holders: Mutex<usize>,
}

// The Swift plugin's entry point, in the app's Xcode project.
#[cfg(target_os = "ios")]
tauri::ios_plugin_binding!(init_plugin_phone);

/// The plugin, registered at start.
pub fn plugin<R: Runtime>() -> TauriPlugin<R> {
    #[cfg(target_os = "android")]
    #[derive(serde::Serialize)]
    struct Handler {
        handler: Channel,
    }

    #[cfg(target_os = "android")]
    #[derive(serde::Deserialize)]
    struct Event {
        link: String,
    }

    tauri::plugin::Builder::new("phone")
        .setup(|app, api| {
            #[cfg(target_os = "android")]
            let plugin = api.register_android_plugin("com.ourstick.OurStick", "PhonePlugin")?;
            #[cfg(target_os = "ios")]
            let plugin = api.register_ios_plugin(init_plugin_phone)?;
            // iOS hands opened links to the app's run loop instead
            // (`RunEvent::Opened`, see lib.rs).
            #[cfg(target_os = "android")]
            let opened = app.clone();
            #[cfg(target_os = "android")]
            plugin.run_mobile_plugin::<()>(
                "setHandler",
                Handler {
                    handler: Channel::new(move |body| {
                        let link = body.deserialize::<Event>().map(|event| event.link);
                        crate::receiving::opened::arrived(&opened, &link.unwrap_or_default());
                        Ok(())
                    }),
                },
            )?;
            app.manage(Phone {
                plugin,
                screen_holders: Mutex::new(0),
                sending_holders: Mutex::new(0),
            });
            Ok(())
        })
        .build()
}

/// While held (by any number at once), the screen stays on: Android stops
/// a download once the screen is off and the phone locked.
pub struct ScreenOn<R: Runtime>(AppHandle<R>);

impl<R: Runtime> ScreenOn<R> {
    pub fn hold(app: &AppHandle<R>) -> anyhow::Result<Self> {
        screen_holders(app, true)?;
        Ok(Self(app.clone()))
    }
}

impl<R: Runtime> Drop for ScreenOn<R> {
    fn drop(&mut self) {
        if let Err(error) = screen_holders(&self.0, false) {
            tracing::warn!(error = %format!("{error:#}"), "the screen was not let go");
        }
    }
}

/// One holder more (`more`) or less; the screen is kept on from the first
/// and let go after the last.
fn screen_holders<R: Runtime>(app: &AppHandle<R>, more: bool) -> anyhow::Result<()> {
    let phone = phone(app)?;
    held(&phone.plugin, &phone.screen_holders, "keepScreenOn", more)
}

/// While held (by every thing sent), sending goes on in the background
/// (ADR 0029): Android's user-initiated job, from Android 14.
#[cfg(target_os = "android")]
pub struct KeepSending<R: Runtime>(AppHandle<R>);

#[cfg(target_os = "android")]
impl<R: Runtime> KeepSending<R> {
    pub fn hold(app: &AppHandle<R>) -> anyhow::Result<Self> {
        let phone = phone(app)?;
        held(&phone.plugin, &phone.sending_holders, "keepSending", true)?;
        Ok(Self(app.clone()))
    }
}

#[cfg(target_os = "android")]
impl<R: Runtime> Drop for KeepSending<R> {
    fn drop(&mut self) {
        let let_go = phone(&self.0)
            .and_then(|phone| held(&phone.plugin, &phone.sending_holders, "keepSending", false));
        if let Err(error) = let_go {
            tracing::warn!(error = %format!("{error:#}"), "sending in the background was not let go");
        }
    }
}

/// One holder of `holders` more (`more`) or less: `command` is told `on`
/// at the first and `off` after the last.
fn held<R: Runtime>(
    plugin: &PluginHandle<R>,
    holders: &Mutex<usize>,
    command: &str,
    more: bool,
) -> anyhow::Result<()> {
    #[derive(serde::Serialize)]
    struct Keep {
        on: bool,
    }

    let mut holders = holders
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let before = *holders;
    *holders = if more {
        before + 1
    } else {
        before.saturating_sub(1)
    };
    if (before == 0) != (*holders == 0) {
        plugin.run_mobile_plugin::<()>(command, Keep { on: more })?;
    }
    Ok(())
}

/// Opens `folder` in Files: in `Download/OurStick` on Android, in the
/// app's `Documents` on iOS (the Files app's "On My iPhone › OurStick").
pub fn open_folder<R: Runtime>(app: &AppHandle<R>, folder: &std::path::Path) -> anyhow::Result<()> {
    #[derive(serde::Serialize)]
    struct OpenFolder {
        path: String,
    }

    phone(app)?.plugin.run_mobile_plugin::<()>(
        "openFolder",
        OpenFolder {
            path: folder.to_string_lossy().into_owned(),
        },
    )?;
    Ok(())
}

/// The system's picker for `pick`, waiting for the user: each chosen
/// place's content URI and name, kept readable (ADR 0029). Blocking.
#[cfg(target_os = "android")]
pub fn choose<R: Runtime>(
    app: &AppHandle<R>,
    pick: crate::pick::Pick,
) -> anyhow::Result<Vec<(String, String)>> {
    #[derive(serde::Serialize)]
    struct Choose {
        pick: crate::pick::Pick,
    }

    #[derive(serde::Deserialize)]
    struct One {
        uri: String,
        name: String,
    }

    #[derive(serde::Deserialize)]
    struct Chosen {
        chosen: Vec<One>,
    }

    let chosen: Chosen = phone(app)?
        .plugin
        .run_mobile_plugin("choose", Choose { pick })?;
    Ok(chosen
        .chosen
        .into_iter()
        .map(|one| (one.uri, one.name))
        .collect())
}

/// The link out of the app through the plugin's `command` (`shareLink`,
/// `copyLink`); never logged.
#[cfg(target_os = "android")]
pub fn link_out<R: Runtime>(app: &AppHandle<R>, command: &str, link: String) -> anyhow::Result<()> {
    #[derive(serde::Serialize)]
    struct Link {
        link: String,
    }

    phone(app)?
        .plugin
        .run_mobile_plugin::<()>(command, Link { link })?;
    Ok(())
}

/// The content URIs whose read grant this app keeps (ADR 0029). Blocking.
#[cfg(target_os = "android")]
pub fn kept_grants<R: Runtime>(
    app: &AppHandle<R>,
) -> anyhow::Result<std::collections::HashSet<String>> {
    #[derive(serde::Deserialize)]
    struct Kept {
        uris: Vec<String>,
    }

    let kept: Kept = phone(app)?.plugin.run_mobile_plugin("keptGrants", ())?;
    Ok(kept.uris.into_iter().collect())
}

/// Gives back every read grant no stick of `store` uses any more, kept
/// when it was chosen (ADR 0029): Android keeps at most 512. At start
/// only, so a place being chosen meanwhile never loses its grant.
/// Blocking.
#[cfg(target_os = "android")]
pub fn tidy_grants<R: Runtime>(
    app: &AppHandle<R>,
    store: &dyn ourstick_core::Store,
) -> anyhow::Result<()> {
    #[derive(serde::Serialize)]
    struct Release {
        uris: Vec<String>,
    }

    let mut used = std::collections::HashSet::new();
    for stick in store.owned_sticks()? {
        for entry in store.linked_entries(&stick.stick_id)? {
            if let Some(chosen) = crate::documents::paths::chosen(&entry.path) {
                used.insert(chosen.uri);
            }
        }
    }
    let uris: Vec<String> = kept_grants(app)?
        .into_iter()
        .filter(|uri| !used.contains(uri))
        .collect();
    if !uris.is_empty() {
        tracing::info!(
            count = uris.len(),
            "read grants no stick uses are given back"
        );
        phone(app)?
            .plugin
            .run_mobile_plugin::<()>("releaseGrants", Release { uris })?;
    }
    Ok(())
}

/// Whether sending goes on in the background on this phone (Android 14+,
/// ADR 0029).
#[cfg(target_os = "android")]
pub fn sends_in_background<R: Runtime>(app: &AppHandle<R>) -> anyhow::Result<bool> {
    #[derive(serde::Deserialize)]
    struct Answer {
        yes: bool,
    }

    let answer: Answer = phone(app)?
        .plugin
        .run_mobile_plugin("sendsInBackground", ())?;
    Ok(answer.yes)
}

fn phone<R: Runtime>(app: &AppHandle<R>) -> anyhow::Result<tauri::State<'_, Phone<R>>> {
    app.try_state::<Phone<R>>()
        .ok_or_else(|| anyhow::anyhow!("the app's phone plugin did not start"))
}
