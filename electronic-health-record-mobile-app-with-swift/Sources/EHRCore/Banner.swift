import Foundation

/// The national health number: which identifier system it is in, and how it is written.
///
/// The system is a deployment's setting (NV-5). Only a number of the default system is stripped, joined and grouped; any
/// other is shown and compared exactly as stored, as the service looks it up (`identifier_key`).
public enum NationalNumber {
    /// The identifier system URI where a deployment sets none (UI `NATIONAL_NUMBER_SYSTEM`).
    public static let system = "https://fhir.nhs.uk/Id/nhs-number"

    /// The system a deployment's setting names; the default for an absent or blank one.
    public static func configured(_ setting: String?) -> String {
        let named = setting?.trimmingCharacters(in: .whitespacesAndNewlines) ?? ""
        return named.isEmpty ? system : named
    }

    /// What makes two values of `system` the same number, and what a search sends.
    static func key(_ value: String, system: String) -> String {
        system == self.system ? digits(value) : value
    }

    /// A number as written ("943 476 5919", "943-476-5919") without its spaces and hyphens (UI `nationalNumberDigits`).
    public static func digits(_ text: String) -> String {
        text.filter { !$0.isWhitespace && $0 != "-" }
    }

    /// Every different national health number among `identifiers`, in record order (UI `nationalNumbers`). In the default
    /// system they are digits, and a number written twice, with or without spaces, is one number.
    public static func all(in identifiers: [Identifier], system: String = NationalNumber.system) -> [String] {
        var seen = Set<String>()
        return identifiers.filter { $0.system == system }.map { key($0.value, system: system) }
            .filter { seen.insert($0).inserted }
    }

    /// What a reader is shown: every different number, never only the first (CQ-47, CQ-65); `nil` for none.
    public static func text(for identifiers: [Identifier], system: String = NationalNumber.system) -> String? {
        let numbers = all(in: identifiers, system: system)
        let shown = system == self.system ? numbers.map(display) : numbers
        return shown.isEmpty ? nil : shown.joined(separator: ", ")
    }

    /// A number of the default system: ten digits as `3 3 4` groups; anything else as stored (UI `nationalNumberDisplay`).
    public static func display(_ value: String) -> String {
        guard value.count == 10, value.allSatisfy({ $0.isASCII && $0.isNumber }) else { return value }
        let digits = Array(value)
        return "\(String(digits[0..<3])) \(String(digits[3..<6])) \(String(digits[6...]))"
    }
}

/// The patient banner's words for one stored patient (UI `PatientBanner.svelte`; spec/mobile-apps/index.md §3).
///
/// Every line is whole: nothing here shortens a name or an identifier, and the view must wrap, never truncate
/// (hazard H-061). An absent part says so in words; it is never an empty line.
/// Not here yet: the age (it needs the site's time zone), sex, photo, allergies, death and needs lines.
public struct BannerText: Equatable, Sendable {
    /// Lines that must be read before the identity, in order: drill, then temporary identity.
    public let alerts: [String]
    /// `FAMILY, Given Given`, or "not available".
    public let name: String
    /// "Goes by: Robert" (GN-1); `nil` where it is the first given name and where nobody recorded it.
    public let goesBy: String?
    /// "Twin 2 of 2" (MB-1); `nil` for a person born alone and where nobody recorded it.
    public let multipleBirth: String?
    /// `Born: …`.
    public let born: String
    /// `National health number: …`: every different one, separated by ", " (CQ-65).
    public let nationalNumber: String
    /// `Other identifier: …`, the first identifier of another system.
    public let otherIdentifier: String

    /// The banner for `stored`, in `strings`; `nationalSystem` is the deployment's (`NationalNumber.configured`).
    public init(stored: StoredPatient, strings: Strings = .english, nationalSystem: String = NationalNumber.system) {
        let p = stored.patient
        var alerts: [String] = []
        if stored.drill { alerts.append(strings.bannerDrill) }
        if p.temporaryIdentity { alerts.append(strings.bannerTemporaryIdentity) }
        self.alerts = alerts

        let first = p.names.first
        let parts = [first?.family?.uppercased(), first?.given.joined(separator: " ")]
            .compactMap { $0 }
            .filter { !$0.isEmpty }
        name = parts.isEmpty ? strings.notAvailable : parts.joined(separator: ", ")

        goesBy = first?.goesBy.flatMap { $0 == first?.given.first ? nil : "\(strings.goesBy): \($0)" }
        multipleBirth = p.multipleBirth.flatMap { $0.kind == .single ? nil : strings.births.text($0) }

        let birth = p.birthDate.flatMap { $0.isEmpty ? nil : $0 } ?? strings.bannerNoBirthDate
        born = "\(strings.bannerBorn): \(birth)"

        let national = NationalNumber.text(for: p.identifiers, system: nationalSystem)
        nationalNumber = "\(strings.bannerNationalNumber): \(national ?? strings.bannerNone)"

        let other = p.identifiers.first { $0.system != nationalSystem }
        otherIdentifier = "\(strings.bannerOtherId): \(other.map { "\($0.system) \($0.value)" } ?? strings.bannerNone)"
    }

    /// Every line in reading order, as a screen reader should hear the banner.
    public var lines: [String] { alerts + [name, goesBy, multipleBirth, born, nationalNumber, otherIdentifier].compactMap { $0 } }
}
