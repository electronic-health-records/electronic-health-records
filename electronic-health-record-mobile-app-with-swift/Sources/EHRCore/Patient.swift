import Foundation

// The service's patient identity shapes, as `GET /api/patients` answers them. The field names are the matcher's
// `Patient` (electronic-health-record-matcher-with-rust/src/patient.rs) and the service's `Stored`
// (src/patients_store.rs). Every list may be omitted and reads as empty; every single value may be omitted and reads as
// absent (`nil`), never as an empty string or zero.

/// A person's name.
public struct HumanName: Codable, Equatable, Sendable {
    /// The family name, if known.
    public var family: String?
    /// The first given name, then any middle names.
    public var given: [String]
    /// Which of `given` the person goes by (GN-1); `nil` when it is not recorded.
    public var goesBy: String?

    enum CodingKeys: String, CodingKey {
        case family, given
        case goesBy = "goes_by"
    }

    /// A name.
    public init(family: String? = nil, given: [String] = [], goesBy: String? = nil) {
        self.family = family
        self.given = given
        self.goesBy = goesBy
    }

    /// Reads a name, with absent `given` as empty.
    public init(from decoder: any Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        family = try c.decodeIfPresent(String.self, forKey: .family)
        given = try c.decodeIfPresent([String].self, forKey: .given) ?? []
        goesBy = try c.decodeIfPresent(String.self, forKey: .goesBy)
    }
}

/// An identifier such as a national health number.
public struct Identifier: Codable, Equatable, Sendable {
    /// The identifier's system URI.
    public var system: String
    /// The value within that system.
    public var value: String

    /// An identifier.
    public init(system: String, value: String) {
        self.system = system
        self.value = value
    }
}

/// The administrative sex. Absent (`nil`) is not the same as `.unknown`.
public enum AdministrativeSex: String, Codable, Equatable, Sendable {
    /// Male.
    case male
    /// Female.
    case female
    /// Another administrative sex.
    case other
    /// Not known, or no usable answer was given.
    case unknown
}

/// How many babies there were, those who died included (MB-1). An unknown word is an error, as for the sex.
public enum BirthKind: String, Codable, Equatable, Sendable, CaseIterable {
    /// UI `births.kinds.single`.
    case single
    /// UI `births.kinds.twin`.
    case twin
    /// UI `births.kinds.triplet`.
    case triplet
    /// UI `births.kinds.quadruplet`.
    case quadruplet
    /// UI `births.kinds.quintuplet`.
    case quintuplet
    /// UI `births.kinds.sextuplet`.
    case sextuplet
    /// UI `births.kinds.septuplet`.
    case septuplet
    /// UI `births.kinds.octuplet`.
    case octuplet
    /// UI `births.kinds.nonuplet`.
    case nonuplet
    /// UI `births.kinds.multiple`.
    case multiple

    /// The number of babies; `nil` for `.multiple`, where it is not known or is over nine.
    public var babies: Int? { self == .multiple ? nil : BirthKind.allCases.firstIndex(of: self)! + 1 }
}

/// Whether a person was born alone or is one of several. An absent one is not recorded, never born alone.
public struct MultipleBirth: Codable, Equatable, Sendable {
    /// How many there were.
    public var kind: BirthKind
    /// Which baby this was, from 1; `nil` when it is not recorded.
    public var order: Int?

    /// A birth.
    public init(kind: BirthKind, order: Int? = nil) {
        self.kind = kind
        self.order = order
    }
}

/// A patient identity record.
public struct Patient: Codable, Equatable, Sendable {
    /// The record's id once stored.
    public var id: String?
    /// The person's names; the first is the one shown.
    public var names: [HumanName]
    /// The birth date as stored: `YYYY`, `YYYY-MM` or `YYYY-MM-DD`.
    public var birthDate: String?
    /// The administrative sex, if recorded.
    public var sex: AdministrativeSex?
    /// Identifiers.
    public var identifiers: [Identifier]
    /// The names and birth date are placeholders for someone not yet identified.
    public var temporaryIdentity: Bool
    /// The multiple birth, if recorded.
    public var multipleBirth: MultipleBirth?

    enum CodingKeys: String, CodingKey {
        case id, names, sex, identifiers
        case birthDate = "birth_date"
        case temporaryIdentity = "temporary_identity"
        case multipleBirth = "multiple_birth"
    }

    /// A patient.
    public init(
        id: String? = nil,
        names: [HumanName] = [],
        birthDate: String? = nil,
        sex: AdministrativeSex? = nil,
        identifiers: [Identifier] = [],
        temporaryIdentity: Bool = false,
        multipleBirth: MultipleBirth? = nil
    ) {
        self.id = id
        self.names = names
        self.birthDate = birthDate
        self.sex = sex
        self.identifiers = identifiers
        self.temporaryIdentity = temporaryIdentity
        self.multipleBirth = multipleBirth
    }

    /// Reads a patient, with absent lists as empty and absent values as `nil`.
    public init(from decoder: any Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        id = try c.decodeIfPresent(String.self, forKey: .id)
        names = try c.decodeIfPresent([HumanName].self, forKey: .names) ?? []
        birthDate = try c.decodeIfPresent(String.self, forKey: .birthDate)
        sex = try c.decodeIfPresent(AdministrativeSex.self, forKey: .sex)
        identifiers = try c.decodeIfPresent([Identifier].self, forKey: .identifiers) ?? []
        temporaryIdentity = try c.decodeIfPresent(Bool.self, forKey: .temporaryIdentity) ?? false
        multipleBirth = try c.decodeIfPresent(MultipleBirth.self, forKey: .multipleBirth)
    }
}

/// One stored version of a patient.
public struct StoredPatient: Codable, Equatable, Sendable {
    /// The server's id.
    public var id: String
    /// 1 for the first version.
    public var version: Int
    /// Who wrote this version.
    public var author: String
    /// The identity record.
    public var patient: Patient
    /// A drill or test record, not a real person.
    public var drill: Bool

    /// A stored version.
    public init(id: String, version: Int, author: String, patient: Patient, drill: Bool = false) {
        self.id = id
        self.version = version
        self.author = author
        self.patient = patient
        self.drill = drill
    }

    /// Reads a stored version, with absent `drill` as `false`.
    public init(from decoder: any Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        id = try c.decode(String.self, forKey: .id)
        version = try c.decode(Int.self, forKey: .version)
        author = try c.decode(String.self, forKey: .author)
        patient = try c.decode(Patient.self, forKey: .patient)
        drill = try c.decodeIfPresent(Bool.self, forKey: .drill) ?? false
    }
}

/// The answer to `GET /api/patients`.
public struct PatientSearchResults: Codable, Equatable, Sendable {
    /// The matches, up to `limit`.
    public var results: [StoredPatient]
    /// The most results the service returns.
    public var limit: Int
    /// The search names somebody who may not be shown; the service leaves this out otherwise.
    public var notViewable: Bool?

    enum CodingKeys: String, CodingKey {
        case results, limit
        case notViewable = "not_viewable"
    }

    /// Reads the service's JSON.
    public static func decode(_ data: Data) throws -> PatientSearchResults {
        try JSONDecoder().decode(PatientSearchResults.self, from: data)
    }
}
