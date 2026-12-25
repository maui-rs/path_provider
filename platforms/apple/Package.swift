// swift-tools-version: 5.9
import PackageDescription

let package = Package(
    name: "Mauipath_provider",
    platforms: [.iOS(.v15), .macOS(.v12), .tvOS(.v15), .watchOS("26.0")],
    products: [.library(name: "Mauipath_provider", type: .static, targets: ["Mauipath_provider"])],
    targets: [.target(name: "Mauipath_provider", path: "Sources")]
)
