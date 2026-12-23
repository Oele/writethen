// swift-tools-version: 6.0
// The macOS application. `Core` wraps the C interface of WriteThen's Rust core and builds
// anywhere; `WriteThen` is the application itself. Build with build.sh, which builds the Rust
// library first and says where it is.
import PackageDescription

var targets: [Target] = [
    .systemLibrary(name: "CWriteThen"),
    .target(name: "Core", dependencies: ["CWriteThen"]),
    .testTarget(name: "CoreTests", dependencies: ["Core"]),
]
#if os(macOS)
targets.append(.executableTarget(name: "WriteThen", dependencies: ["Core"]))
#endif

let package = Package(
    name: "WriteThen", platforms: [.macOS(.v13)], targets: targets, swiftLanguageModes: [.v5])
