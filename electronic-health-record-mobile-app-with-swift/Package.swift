// swift-tools-version: 6.0
// Electronic Health Record for iOS and iPadOS (spec/mobile-apps, MP-2). NOT FOR CLINICAL USE.
//
// EHRCore has no UI and no networking: the rules the app follows, each with a test that runs on macOS (`swift test`).
// EHRAppUI is the SwiftUI screens, built from Lily Design System; the app target in App/ is a thin shell around it.
// Lily is not published yet, so it comes from the pinned checkout that `sh ../scripts/fetch-lily.sh` makes (MP-3).
import PackageDescription

let package = Package(
    name: "ElectronicHealthRecordMobile",
    defaultLocalization: "en",
    platforms: [.iOS(.v18), .macOS(.v15)],
    products: [
        .library(name: "EHRCore", targets: ["EHRCore"]),
        .library(name: "EHRAppUI", targets: ["EHRAppUI"]),
    ],
    dependencies: [
        .package(path: "../vendor/lily-design-system/lily-design-system-swift"),
    ],
    targets: [
        .target(name: "EHRCore"),
        .target(
            name: "EHRAppUI",
            dependencies: [
                "EHRCore",
                .product(name: "LilyUI", package: "lily-design-system-swift"),
            ]
        ),
        .testTarget(name: "EHRCoreTests", dependencies: ["EHRCore"]),
        .testTarget(name: "EHRAppUITests", dependencies: ["EHRAppUI", "EHRCore"]),
    ],
    swiftLanguageModes: [.v6]
)
