import Foundation

/// The words of a multiple birth (MB-1; UI `births`).
public struct Births: Equatable, Sendable {
    /// "Birth order".
    public var order: String
    /// "Not recorded".
    public var unset: String
    /// "{kind} {order} of {count}".
    public var place: String
    /// One word for each `BirthKind`, in the order of its cases.
    public var kinds: [String]

    /// A birth in words, "Twin 2 of 2". An order that is not recorded is said, and so is a number of babies not known.
    public func text(_ birth: MultipleBirth) -> String {
        let kind = kinds[BirthKind.allCases.firstIndex(of: birth.kind)!]
        if birth.kind == .single { return kind }
        guard let babies = birth.kind.babies, let number = birth.order else {
            return "\(kind) · \(order): \(birth.order.map(String.init) ?? unset)"
        }
        return
            place
            .replacingOccurrences(of: "{kind}", with: kind)
            .replacingOccurrences(of: "{order}", with: String(number))
            .replacingOccurrences(of: "{count}", with: String(babies))
    }
}

/// The app's words (spec/mobile-apps/index.md §3 item 7). Where a key has the web UI's meaning it has the web UI's name
/// and English (electronic-health-record-ui-with-svelte/src/lib/strings.ts). English is the source. The other 51 locales
/// are in `StringsTables.swift`, chosen by `Locales`, machine-written and not reviewed by any speaker (WL-9).
public struct Strings: Equatable, Sendable {
    /// The product name (UI `homeTitle`).
    public var homeTitle: String
    /// The not-for-clinical-use notice (UI `notClinical`).
    public var notClinical: String
    /// The prefix of a warning, read before it (app only).
    public var warningPrefix: String
    /// A missing value (UI `notAvailable`).
    public var notAvailable: String
    /// The banner's accessibility label (UI `bannerLabel`).
    public var bannerLabel: String
    /// UI `bannerBorn`.
    public var bannerBorn: String
    /// UI `bannerNoBirthDate`.
    public var bannerNoBirthDate: String
    /// UI `bannerNationalNumber`.
    public var bannerNationalNumber: String
    /// UI `bannerOtherId`.
    public var bannerOtherId: String
    /// UI `bannerNone`.
    public var bannerNone: String
    /// UI `bannerDrill`.
    public var bannerDrill: String
    /// UI `bannerTemporaryIdentity`.
    public var bannerTemporaryIdentity: String
    /// The heading over the sample banner on the home screen (app only).
    public var sampleHeading: String
    /// UI `signInRequired`.
    public var signInRequired: String
    /// UI `forbidden`.
    public var forbidden: String
    /// UI `rateLimited`.
    public var rateLimited: String
    /// UI `searchNothing`.
    public var searchNothing: String
    /// UI `noResults`.
    public var noResults: String
    /// UI `error`.
    public var error: String
    /// UI `names.goesBy`.
    public var goesBy: String
    /// UI `births`.
    public var births: Births

    /// English, the source.
    public static let english = Strings(
        homeTitle: "Electronic Health Record",
        notClinical: "Not for clinical use. Do not enter real patient data.",
        warningPrefix: "Important",
        notAvailable: "not available",
        bannerLabel: "Patient banner",
        bannerBorn: "Born",
        bannerNoBirthDate: "Birth date not recorded",
        bannerNationalNumber: "National health number",
        bannerOtherId: "Other identifier",
        bannerNone: "none recorded",
        bannerDrill: "DRILL — NOT A REAL PATIENT. Nothing recorded here belongs to a person.",
        bannerTemporaryIdentity:
            "TEMPORARY IDENTITY — NOT YET IDENTIFIED. The name and birth date are placeholders, not this person's own.",
        sampleHeading: "Sample patient (synthetic)",
        signInRequired: "Sign in to continue.",
        forbidden: "Your role does not allow this.",
        rateLimited: "Too many requests just now. This one was not carried out and nothing was changed. Wait a moment and try again.",
        searchNothing: "Enter at least one search term.",
        noResults: "No patient matches.",
        error: "The request failed. Do not assume that it was done, or that there is nothing to show.",
        goesBy: "Goes by",
        births: Births(
            order: "Birth order", unset: "Not recorded", place: "{kind} {order} of {count}",
            kinds: [
                "Single birth",
                "Twin",
                "Triplet",
                "Quadruplet",
                "Quintuplet",
                "Sextuplet",
                "Septuplet",
                "Octuplet",
                "Nonuplet",
                "Multiple birth, number not known or over nine",
            ])
    )
}
