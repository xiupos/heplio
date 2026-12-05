// Only the network: what to ask and how to read the answers is Core's

import Foundation
#if canImport(FoundationNetworking)
import FoundationNetworking
#endif

struct Failure: LocalizedError {
    let errorDescription: String?

    init(_ message: String) {
        errorDescription = message
    }
}

enum Fetch {
    /// As INSPIRE asks of its clients
    private static let userAgent: String = {
        let version = Bundle.main.object(forInfoDictionaryKey: "CFBundleShortVersionString") as? String ?? "0"
        return "Heplio/\(version) (iOS; https://github.com/xiupos/heplio)"
    }()

    /// No cache. Either fails after 30 seconds without data, so that a stalled network says so
    private static let short = session(30)
    private static let long = session(300)

    private static func session(_ seconds: Double) -> URLSession {
        let config = URLSessionConfiguration.ephemeral
        config.urlCache = nil
        config.requestCachePolicy = .reloadIgnoringLocalCacheData
        config.timeoutIntervalForRequest = 30
        config.timeoutIntervalForResource = seconds
        config.httpAdditionalHeaders = ["User-Agent": userAgent]
        return URLSession(configuration: config)
    }

    static func search(_ query: Query, page: Int) async throws -> (total: Int, records: [Record]) {
        guard let found = parseSearch(try await get(listURL(query, page: page))) else {
            throw Failure("INSPIRE gave an answer Heplio cannot read.")
        }
        return found
    }

    static func paper(_ recid: Int) async throws -> Record {
        guard let paper = parseSearch(try await get(paperURL(recid)))?.records.first else {
            throw Failure("INSPIRE does not have it.")
        }
        return paper
    }

    static func bibtex(_ recid: Int) async throws -> String {
        String(decoding: try await get(bibtexURL(recid)), as: UTF8.self).trimmed + "\n"
    }

    static func listBibtex(_ query: Query, page: Int) async throws -> String {
        String(decoding: try await get(listBibtexURL(query, page: page)), as: UTF8.self).trimmed
    }

    static func pdf(_ arxiv: String) async throws -> Data {
        let data = try await get(pdfURL(arxiv), session: long)
        guard data.starts(with: Data("%PDF-".utf8)) else { throw Failure("arXiv gave no PDF.") }
        return data
    }

    /// A connection the network dropped meanwhile fails the first request; the retry, on a new one, does not
    private static let dropped: Set<URLError.Code> = [.networkConnectionLost, .cannotConnectToHost,
                                                      .secureConnectionFailed]

    /// Details go to the console. A view's task, cancelled when it goes, throws `CancellationError`: no
    /// failure to show
    private static func get(_ url: URL, session: URLSession = short) async throws -> Data {
        let host = url.host?.contains("arxiv") == true ? "arXiv" : "INSPIRE"
        var answer: (Data, URLResponse)?
        for attempt in 1...2 where answer == nil {
            do {
                answer = try await session.data(from: url)
            } catch {
                let code = (error as? URLError)?.code
                if Task.isCancelled || code == .cancelled { throw CancellationError() }
                print("\(url): \(error)")
                guard attempt == 1, let code, dropped.contains(code) else {
                    throw Failure("\(host) cannot be reached.")
                }
            }
        }
        guard let (data, response) = answer else { throw Failure("\(host) cannot be reached.") }
        switch (response as? HTTPURLResponse)?.statusCode ?? 0 {
        case 200..<300: return data
        case 404: throw Failure("\(host) does not have it.")
        case 429: throw Failure("\(host) is limiting requests: wait a few seconds.")
        case let code: throw Failure("\(host) answered with error \(code).")
        }
    }
}
