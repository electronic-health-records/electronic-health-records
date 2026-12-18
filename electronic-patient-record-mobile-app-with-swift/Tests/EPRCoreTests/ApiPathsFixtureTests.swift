import Foundation
import Testing

@testable import EPRCore

/// The paths the Android app also runs (AC-10): both refuse the same ones, with an error and never by stopping the app.
private struct Paths: Decodable {
    let accepted: [String]
    let refused: [String]

    static func load() throws -> Paths {
        let root = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent().deletingLastPathComponent().deletingLastPathComponent()
            .deletingLastPathComponent()
        let file = root.appendingPathComponent("spec/mobile-apps/fixtures/api-paths.json")
        return try JSONDecoder().decode(Paths.self, from: Data(contentsOf: file))
    }
}

@Suite struct ApiPathsFixtureTests {
    private let base = URL(string: "https://epr.example.org")!

    @Test func everyAcceptedPathIsSentAsWritten() throws {
        let paths = try Paths.load().accepted
        #expect(paths.count >= 5)
        for path in paths {
            let r = try ApiRequest.get(base: base, path: path, apiVersion: "1")
            #expect(r.url.absoluteString == "https://epr.example.org" + path)
        }
    }

    @Test func everyRefusedPathIsATypedError() throws {
        let paths = try Paths.load().refused
        #expect(paths.count >= 20)
        for path in paths {
            #expect(throws: ApiRequestError.badPathSegment, "\(path.debugDescription)") {
                try ApiRequest.get(base: base, path: path, apiVersion: "1")
            }
        }
    }
}
