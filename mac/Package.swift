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
// Sparkle gets new versions of the application (Updates.swift). It is the whole of the release, by its checksum;
// build.sh puts it into the application, where the program looks for it.
targets += [
    .binaryTarget(
        name: "Sparkle",
        url: "https://github.com/sparkle-project/Sparkle/releases/download/2.11.1/Sparkle-for-Swift-Package-Manager.zip",
        checksum: "a2117a9371eae8058cee212525e16c0613b553ab068e66e70642e3b0a3ef9628"),
    .executableTarget(
        name: "WriteThen", dependencies: ["Core", "Sparkle"],
        linkerSettings: [.unsafeFlags(["-Xlinker", "-rpath", "-Xlinker", "@executable_path/../Frameworks"])]),
]
#endif

let package = Package(
    name: "WriteThen", platforms: [.macOS(.v13)], targets: targets, swiftLanguageModes: [.v5])
