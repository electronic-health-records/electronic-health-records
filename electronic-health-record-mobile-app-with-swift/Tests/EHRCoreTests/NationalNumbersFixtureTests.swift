import Foundation
import Testing

@testable import EHRCore

/// The cases the web UI and the Android app also run (CQ-65): the three banners must say the same thing.
private struct Fixture: Decodable {
    struct Case: Decodable {
        let name: String
        let identifiers: [Identifier]
        let national: String?
        let other: String?
    }
    struct SecondCountry: Decodable {
        let system: String
        let cases: [Case]
    }
    let cases: [Case]
    let secondCountry: SecondCountry

    enum CodingKeys: String, CodingKey {
        case cases
        case secondCountry = "second_country"
    }

    static func load() throws -> Fixture {
        // Tests/EHRCoreTests/<this file>: the repository root is three directories above the package.
        let root = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent().deletingLastPathComponent().deletingLastPathComponent()
            .deletingLastPathComponent()
        let file = root.appendingPathComponent("spec/mobile-apps/fixtures/national-numbers.json")
        return try JSONDecoder().decode(Fixture.self, from: Data(contentsOf: file))
    }
}

@Suite struct NationalNumbersFixtureTests {
    @Test func theBannerShowsWhatTheSharedFixtureSays() throws {
        let fixture = try Fixture.load()
        #expect(fixture.cases.count > 5)
        let strings = Strings.english
        for c in fixture.cases {
            let b = BannerText(
                stored: StoredPatient(id: "p1", version: 1, author: "u1", patient: Patient(identifiers: c.identifiers)))
            #expect(
                b.nationalNumber == "\(strings.bannerNationalNumber): \(c.national ?? strings.bannerNone)",
                "\(c.name)")
            #expect(b.otherIdentifier == "\(strings.bannerOtherId): \(c.other ?? strings.bannerNone)", "\(c.name)")
        }
    }

    @Test func aSecondCountrysSystemIsShownAsStored() throws {
        let second = try Fixture.load().secondCountry
        #expect(second.system != NationalNumber.system && second.cases.count > 3)
        let strings = Strings.english
        for c in second.cases {
            let b = BannerText(
                stored: StoredPatient(id: "p1", version: 1, author: "u1", patient: Patient(identifiers: c.identifiers)),
                nationalSystem: second.system)
            #expect(
                b.nationalNumber == "\(strings.bannerNationalNumber): \(c.national ?? strings.bannerNone)",
                "\(c.name)")
            #expect(b.otherIdentifier == "\(strings.bannerOtherId): \(c.other ?? strings.bannerNone)", "\(c.name)")
        }
    }

    @Test func theSettingNamesTheSystemAndABlankOneIsTheDefault() {
        #expect(NationalNumber.configured(" urn:oid:1.2.3 ") == "urn:oid:1.2.3")
        for none in [nil, "", "  "] { #expect(NationalNumber.configured(none) == NationalNumber.system) }
    }

    @Test func digitsDropsSpacesAndHyphensOnly() {
        #expect(NationalNumber.digits("943 476-5919") == "9434765919")
        #expect(NationalNumber.digits(" 943.476 ") == "943.476")
    }
}
