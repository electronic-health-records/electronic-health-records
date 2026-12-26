import EHRAppUI
import EHRCore
import Foundation
import SwiftUI

/// The iOS app: a thin shell around EHRAppUI (spec/mobile-apps/index.md §2). NOT FOR CLINICAL USE.
@main
struct ElectronicHealthRecordApp: App {
    @Environment(\.scenePhase) private var scenePhase

    /// The deployment's identifier system for the national health number (NV-5), from Info.plist.
    private let nationalSystem = NationalNumber.configured(
        Bundle.main.object(forInfoDictionaryKey: "EHRNationalNumberSystem") as? String)

    init() {
        // Spec privacy requirement: never write HTTP responses or patient data to URLCache on disk.
        URLCache.shared = URLCache(memoryCapacity: 0, diskCapacity: 0)
    }

    var body: some Scene {
        WindowGroup {
            ZStack {
                HomeView(nationalSystem: nationalSystem)
                // Hide patient content in the iOS app switcher and when backgrounded.
                if scenePhase != .active {
                    Color(.systemBackground)
                        .ignoresSafeArea()
                        .accessibilityHidden(true)
                }
            }
        }
    }
}
