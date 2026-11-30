//! Which store keeps a device's secrets, and opening it (ADR 0021).

#[cfg(target_os = "ios")]
use std::path::Path;

use super::DeviceError;
#[cfg(target_os = "ios")]
use super::DATABASE;
use crate::secrets::{SecretError, SecretStore};
use crate::store::SecretBackend;

/// Where this system keeps secrets by default: the Secret Service on Linux,
/// the keychain on macOS, the Credential Manager on Windows, the Keystore on
/// Android, the app's own keychain on an iPhone (the data protection
/// keychain, as on a Mac since ADR 0021); `None` where OurStick has no
/// keyring backend yet.
pub fn system_keyring_backend() -> Option<SecretBackend> {
    if cfg!(target_os = "android") {
        Some(SecretBackend::AndroidKeystore)
    } else if cfg!(target_os = "ios") {
        Some(SecretBackend::ProtectedKeychain)
    } else if cfg!(target_os = "linux") {
        Some(SecretBackend::SecretService)
    } else if cfg!(target_os = "macos") {
        Some(SecretBackend::Keychain)
    } else if cfg!(windows) {
        Some(SecretBackend::CredentialManager)
    } else {
        None
    }
}

/// Opens this system's keyring (see [`system_keyring_backend`]).
pub fn open_system_keyring() -> Result<Box<dyn SecretStore>, DeviceError> {
    #[cfg(target_os = "linux")]
    return Ok(Box::new(crate::secrets::KeyringStore::secret_service()?));
    #[cfg(target_os = "macos")]
    return Ok(Box::new(crate::secrets::KeyringStore::keychain()?));
    #[cfg(windows)]
    return Ok(Box::new(crate::secrets::KeyringStore::credential_manager()?));
    #[cfg(target_os = "android")]
    return Ok(Box::new(crate::secrets::KeyringStore::android_keystore()?));
    #[cfg(target_os = "ios")]
    return Ok(Box::new(crate::secrets::KeyringStore::protected_keychain()?));
    #[cfg(not(any(
        target_os = "linux",
        target_os = "macos",
        windows,
        target_os = "android",
        target_os = "ios"
    )))]
    Err(DeviceError::Secret(SecretError::Unavailable {
        store: "the system keyring".to_owned(),
        reason: "OurStick has no keyring backend for this system yet".to_owned(),
    }))
}

/// An iPhone's first start, with no database in `data_dir` (ADR 0027 §4,
/// ADR 0029 §7): the keychain items an earlier install left (iOS keeps them
/// after an uninstall) belong to no stick, and are deleted before any key
/// is made; how many. Nothing is done when the database is there.
#[cfg(target_os = "ios")]
pub fn forget_keys_of_an_earlier_install(data_dir: &Path) -> Result<usize, DeviceError> {
    if data_dir.join(DATABASE).exists() {
        return Ok(0);
    }
    Ok(crate::secrets::KeyringStore::protected_keychain()?.forget_all()?)
}

/// Opens the system store `backend` names (ADR 0021, rule 2): a device's
/// keys are read where its row says they are, never where this system keeps
/// them by default. A key file needs its passphrase, so it is opened by the
/// front end; a store of another system is refused.
pub fn open_keyring(backend: &SecretBackend) -> Result<Box<dyn SecretStore>, DeviceError> {
    match backend {
        #[cfg(target_os = "linux")]
        SecretBackend::SecretService => {
            Ok(Box::new(crate::secrets::KeyringStore::secret_service()?))
        }
        #[cfg(target_os = "macos")]
        SecretBackend::Keychain => Ok(Box::new(crate::secrets::KeyringStore::keychain()?)),
        #[cfg(any(target_os = "macos", target_os = "ios"))]
        SecretBackend::ProtectedKeychain => {
            Ok(Box::new(crate::secrets::KeyringStore::protected_keychain()?))
        }
        #[cfg(windows)]
        SecretBackend::CredentialManager => {
            Ok(Box::new(crate::secrets::KeyringStore::credential_manager()?))
        }
        #[cfg(target_os = "android")]
        SecretBackend::AndroidKeystore => {
            Ok(Box::new(crate::secrets::KeyringStore::android_keystore()?))
        }
        other => Err(DeviceError::Secret(SecretError::Unavailable {
            store: backend_name(other),
            reason: "this system does not have it, or it needs a passphrase".to_owned(),
        })),
    }
}

/// How a backend is named in messages.
pub fn backend_name(backend: &SecretBackend) -> String {
    match backend {
        SecretBackend::SecretService => "the Secret Service".to_owned(),
        SecretBackend::Keychain => "the macOS keychain".to_owned(),
        SecretBackend::ProtectedKeychain => "the macOS data protection keychain".to_owned(),
        SecretBackend::CredentialManager => "the Windows Credential Manager".to_owned(),
        SecretBackend::AndroidKeystore => "the Android Keystore".to_owned(),
        SecretBackend::KeyFile(path) => format!("the key file {}", path.display()),
    }
}
