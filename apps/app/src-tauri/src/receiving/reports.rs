//! A received stick's reports to its owner (ADR 0015): the reporter beside
//! each receive, and the one report a pause or a forget sends.

use std::sync::Arc;
use std::time::Duration;

use ourstick_core::clock::SystemClock;
use ourstick_core::device::random_key;
use ourstick_core::download::{Reporter, REPORT_DEADLINE};
use ourstick_core::received::{reader_key, reader_key_if_any};
use ourstick_core::report::{ReportState, WaitReason};
use ourstick_core::transport::iroh::{IrohConfig, IrohReportSender, Network};
use ourstick_core::transport::Fetcher;
use ourstick_core::{StickId, Ticket};
use tauri::{AppHandle, Manager};

use crate::state::AppState;

/// How long a pause or a forget waits for its report to reach the owner.
pub const ENDING_DEADLINE: Duration = Duration::from_secs(3);

/// The reporter for a received stick, with this computer's reader key for
/// it (made and kept the first time) and the name its receiver chose, if
/// any. `None` if the key cannot be had: reports never stop a receive.
pub(super) async fn reporter_for(
    app: &AppHandle,
    stick_id: StickId,
    ticket: Ticket,
) -> Option<Arc<Reporter>> {
    let store = app.state::<AppState>().store.clone();
    let keys = store.clone();
    let made = super::work(move || {
        let secrets = crate::keys::secrets(keys.as_ref())?;
        Ok(reader_key(secrets.as_ref(), &stick_id)?)
    })
    .await;
    match made {
        Ok(key) => Some(Arc::new(Reporter::new(
            ticket,
            key,
            store,
            Arc::new(SystemClock),
        ))),
        Err(why) => {
            tracing::warn!(%why, "a received stick reports nothing to its owner");
            None
        }
    }
}

/// A receive's last report, as it ends. Stopped until the user acts: the
/// owner hears it waits, rather than seeing the last percent for months.
/// Ended well (a phone's receive, which does not follow the stick): what
/// the pump had not sent yet, such as "has all of it", which would
/// otherwise never go.
pub(super) async fn last_report(
    reporter: Option<&Reporter>,
    fetcher: &impl Fetcher,
    stopped: bool,
) {
    let Some(reporter) = reporter else {
        return;
    };
    let sent = if stopped {
        let waiting = ReportState::Waiting(WaitReason::Other);
        reporter.send_now(fetcher, waiting, REPORT_DEADLINE).await
    } else {
        reporter.flush(fetcher, REPORT_DEADLINE).await
    };
    if let Err(error) = sent {
        tracing::debug!(%error, "a receive's last report did not reach the owner");
    }
}

/// Tells the owner `state` (paused, forgotten) once, if this computer
/// ever reported to it and it can be reached within [`ENDING_DEADLINE`];
/// about the version last received whole. With an endpoint of its own and
/// no blob store, so the stick's store is never held twice. Never fails:
/// the owner may well be away.
pub(super) async fn report_once(app: &AppHandle, stick_id: StickId, state: ReportState) {
    let app_state = app.state::<AppState>();
    let store = app_state.store.clone();
    let known = super::work(move || {
        let secrets = crate::keys::secrets(store.as_ref())?;
        let Some(key) = reader_key_if_any(secrets.as_ref(), &stick_id)? else {
            return Ok(None);
        };
        let ticket = super::read_ticket(secrets.as_ref(), &stick_id)?;
        let seq = store
            .joined_stick(&stick_id)?
            .and_then(|joined| joined.completed)
            .map_or(0, |completed| completed.seq);
        Ok(Some((key, ticket, seq)))
    })
    .await;
    let Ok(Some((key, ticket, seq))) = known else {
        return;
    };
    let reporter = Reporter::new(ticket, key, app_state.store.clone(), Arc::new(SystemClock));
    reporter.set_version(seq);
    let config = IrohConfig::new(random_key(), Network::Public);
    let Ok(sender) = IrohReportSender::start(&config).await else {
        return;
    };
    if reporter
        .send_now(&sender, state, ENDING_DEADLINE)
        .await
        .is_err()
    {
        tracing::debug!("the owner was not told of a pause or a forget");
    }
    sender.close().await;
}

/// How senders see this computer: its kind, which every report says, and
/// the name its receiver chose, if any.
#[derive(Debug, PartialEq, Eq, serde::Serialize)]
pub struct SeenAs {
    /// "macos", "windows", "linux", "other", as a report says it.
    kind: &'static str,
    name: Option<String>,
}

/// How senders see this computer now.
pub fn seen_as(store: &dyn ourstick_core::store::Store) -> anyhow::Result<SeenAs> {
    use ourstick_core::report::ComputerKind;
    let kind = match ComputerKind::this() {
        ComputerKind::MacOs => "macos",
        ComputerKind::Windows => "windows",
        ComputerKind::Linux => "linux",
        ComputerKind::Other => "other",
    };
    Ok(SeenAs {
        kind,
        name: store.receiver_name()?,
    })
}

/// Sets the name senders see from what the receiver typed: trimmed, empty
/// clears it, checked as reports check it (ADR 0015, rule 4).
pub fn set_name(store: &dyn ourstick_core::store::Store, typed: &str) -> anyhow::Result<()> {
    Ok(store.set_receiver_name(checked_name(typed)?)?)
}

/// What the receiver typed, trimmed (empty is none), or why it is refused.
fn checked_name(typed: &str) -> anyhow::Result<Option<&str>> {
    let name = typed.trim();
    let name = (!name.is_empty()).then_some(name);
    if name.is_some_and(|name| !ourstick_core::report::name_is_allowed(name)) {
        anyhow::bail!("A name is at most 40 characters, with no invisible ones.");
    }
    Ok(name)
}

#[tauri::command]
pub async fn receiver_name(state: tauri::State<'_, AppState>) -> Result<SeenAs, String> {
    let store = state.store.clone();
    super::work(move || seen_as(store.as_ref())).await
}

/// Never asked for: the receiver chooses to give a name.
#[tauri::command]
pub async fn set_receiver_name(
    name: String,
    state: tauri::State<'_, AppState>,
) -> Result<(), String> {
    let store = state.store.clone();
    let data_dir = state.data_dir.clone();
    super::work(move || {
        // A refused name touches nothing.
        checked_name(&name)?;
        crate::keys::ensure_device(store.as_ref(), &data_dir)?;
        set_name(store.as_ref(), &name)
    })
    .await?;
    crate::local_network::remember(&state);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use ourstick_core::store::{Device, MemoryStore, SecretBackend, Store};

    #[test]
    fn a_name_for_senders_is_the_receivers_own_and_checked() {
        let store = MemoryStore::new();
        store
            .create_device(&Device {
                node_id: None,
                secret_backend: SecretBackend::SecretService,
                created_at_ms: 1,
            })
            .unwrap();
        assert_eq!(seen_as(&store).unwrap().name, None);
        set_name(&store, "  Μαρία ").unwrap();
        let seen = seen_as(&store).unwrap();
        assert_eq!(seen.name.as_deref(), Some("Μαρία"));
        assert!(["macos", "windows", "linux", "other"].contains(&seen.kind));
        for bad in ["a\u{202e}b", &"x".repeat(41)] {
            assert!(set_name(&store, bad).is_err(), "{bad:?}");
        }
        assert_eq!(seen_as(&store).unwrap().name.as_deref(), Some("Μαρία"));
        set_name(&store, "   ").unwrap();
        assert_eq!(seen_as(&store).unwrap().name, None);
    }
}
