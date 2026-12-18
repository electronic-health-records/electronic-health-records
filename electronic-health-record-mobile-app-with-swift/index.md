# iOS app: index

| Path | Purpose |
|---|---|
| [AGENTS.md](AGENTS.md) | Rules for agents working on the iOS app |
| [spec/index.md](spec/index.md) | The iOS app's specification |
| `Package.swift` | `EHRCore` (rules, no UI) and `EHRAppUI` (SwiftUI from Lily) |
| `Sources/EHRCore/ApiRequest.swift` | `/api` paths, the `Accepts-version` header, HTTPS only |
| `Sources/EHRCore/Banner.swift` | The patient banner's words; nothing shortened |
| `App/ElectronicHealthRecord.xcodeproj` | The app target |
| `Tests/` | Swift Testing |
