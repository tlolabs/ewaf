# Apple distribution readiness for EWAF 1.0.11

Neither App Store has a submission-ready app archive. This local review used Xcode 27.2, the generated project, the Swift package and a universal development ZIP. No build was submitted to App Store Connect.

## Mac App Store

The EWAF scheme lists Mac destinations only. The application has the existing `com.tlolabs.ewaf` identity, macOS 14 minimum, a Utilities category and copyright metadata. Help now links to the [privacy policy](../../PRIVACY.md). The direct-download bundle includes Sparkle and has no App Sandbox entitlement. Developer ID notarization qualifies a separate distribution channel.

The following work remains before submission.

1. Provide a dedicated Store build that omits Sparkle, its helpers and update controls. Keep signature verification in the direct-download build. Apple requires Store updates and sandboxing under [guideline 2.4.5](https://developer.apple.com/app-store/review/guidelines/#hardware-compatibility).
2. Enable [App Sandbox](https://developer.apple.com/documentation/xcode/configuring-the-macos-app-sandbox) and user-selected read/write access. Exercise choosing, canceling, creating, retrying, and revealing destinations in the signed sandbox. Check preference migration and security-scoped URL lifetimes.
3. Configure Store distribution signing and provisioning for the bundle, archive, validate and complete the listing and privacy disclosures. Check the linked privacy policy against the final build and metadata under [guideline 5.1.1](https://developer.apple.com/app-store/review/guidelines/#privacy).

## iOS App Store

Xcode marks iOS device and simulator destinations incompatible with EWAF. The shared Rust core and C ABI compiled into ARM64 release libraries for iOS devices and the simulator. Neither library is a launchable app. The repository has no iOS app target, mobile assets or mobile lifecycle. The Swift desktop app uses AppKit, Finder, desktop menus and macOS update services.

An iOS version needs native UI and icons, device and simulator library integration, coordinated [Files directory access](https://developer.apple.com/documentation/uikit/providing-access-to-directories) and on-device tests with local and cloud file providers. Preserve the Rust date, conflict and recovery contracts. Review the actual app and SDKs for [required-reason APIs](https://developer.apple.com/documentation/bundleresources/describing-use-of-required-reason-api), then configure signing and validate the iOS archive and privacy declarations.
