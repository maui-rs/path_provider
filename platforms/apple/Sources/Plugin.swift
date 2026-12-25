import Foundation

typealias Completion = @convention(c) (UInt64, UnsafePointer<CChar>?, UnsafePointer<CChar>?) -> Void
enum Failure: LocalizedError {
  case message(String)
  var errorDescription: String? {
    switch self {
    case .message(let value): return value
    }
  }
}

@_cdecl("maui_path_provider_invoke")
func invoke(_ id: UInt64, _ input: UnsafePointer<CChar>, _ finish: @escaping Completion) {
  let data = Data(String(cString: input).utf8)
  let reply: (Any?, Error?) -> Void = { result, error in
    do {
      if let error = error { throw error }
      let encoded = try JSONSerialization.data(
        withJSONObject: result ?? NSNull(), options: [.fragmentsAllowed])
      String(decoding: encoded, as: UTF8.self).withCString { finish(id, $0, nil) }
    } catch {
      error.localizedDescription.withCString { finish(id, nil, $0) }
    }
  }
  do {
    guard let args = try JSONSerialization.jsonObject(with: data) as? [String: Any] else {
      throw Failure.message("Invalid plugin arguments")
    }
    try handle(args, reply)
  } catch { reply(nil, error) }
}

private func handle(_ r: [String: Any], _ done: @escaping (Any?, Error?) -> Void) throws {
  let fm = FileManager.default
  let kind = r["kind"] as? String
  var url: URL?
  switch kind {
  case "appGroup":
    url = fm.containerURL(forSecurityApplicationGroupIdentifier: r["arg"] as? String ?? "")
  case "temporary": url = fm.temporaryDirectory
  case "downloads": url = fm.urls(for: .downloadsDirectory, in: .userDomainMask).first
  case "library": url = fm.urls(for: .libraryDirectory, in: .userDomainMask).first
  case "documents": url = fm.urls(for: .documentDirectory, in: .userDomainMask).first
  case "support": url = fm.urls(for: .applicationSupportDirectory, in: .userDomainMask).first
  case "cache": url = fm.urls(for: .cachesDirectory, in: .userDomainMask).first
  default: throw Failure.message("Unsupported directory")
  }
  if ["temporary", "support", "cache"].contains(kind ?? ""), var dir = url {
    #if os(macOS)
      dir.appendPathComponent(Bundle.main.bundleIdentifier ?? (r["scope"] as? String ?? "app"))
    #endif
    try fm.createDirectory(at: dir, withIntermediateDirectories: true)
    url = dir
  }
  done(url.map { [$0.path] } ?? [], nil)
}
