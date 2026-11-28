// The app's own iOS plugin (ADR 0027), the counterpart of Android's
// PhonePlugin.kt: what Rust cannot reach on an iPhone. Called from
// src/phone.rs. Opened links do not come through here: tao hands Universal
// Links to the app's run loop (RunEvent::Opened, see src/lib.rs).
//
// It belongs in the Xcode project that `tauri ios init` makes on a Mac
// (gen/apple/Sources/ourstick-app/), beside main.mm; this copy is its
// source until that project is in the repo.

import Tauri
import UIKit
import WebKit

class KeepArgs: Decodable {
  let on: Bool
}

class FolderArgs: Decodable {
  let path: String
}

class PhonePlugin: Plugin {
  /// At start: the app's private data stays out of iCloud and computer
  /// backups (ADR 0027 §4), since its database would come back without the
  /// keychain items it names (those never leave the phone).
  override func load(webview: WKWebView) {
    let files = FileManager.default
    guard var support = files.urls(for: .applicationSupportDirectory, in: .userDomainMask).first
    else { return }
    try? files.createDirectory(at: support, withIntermediateDirectories: true)
    var values = URLResourceValues()
    values.isExcludedFromBackup = true
    do {
      try support.setResourceValues(values)
    } catch {
      Logger.error("the app's data could not be kept out of backups: \(error)")
    }
  }

  /// While a download runs the screen stays on: iOS stops it once the app
  /// is not in front (ADR 0027 §7).
  @objc public func keepScreenOn(_ invoke: Invoke) throws {
    let args = try invoke.parseArgs(KeepArgs.self)
    DispatchQueue.main.async {
      UIApplication.shared.isIdleTimerDisabled = args.on
      invoke.resolve()
    }
  }

  /// Opens a received folder (in the app's Documents) in the Files app.
  @objc public func openFolder(_ invoke: Invoke) throws {
    let args = try invoke.parseArgs(FolderArgs.self)
    var components = URLComponents()
    components.scheme = "shareddocuments"
    components.path = args.path
    guard let url = components.url else {
      invoke.reject("not a folder the Files app can open")
      return
    }
    DispatchQueue.main.async {
      UIApplication.shared.open(url) { opened in
        if opened {
          invoke.resolve()
        } else {
          invoke.reject("the Files app did not open the folder")
        }
      }
    }
  }
}

@_cdecl("init_plugin_phone")
func initPlugin() -> Plugin {
  return PhonePlugin()
}
