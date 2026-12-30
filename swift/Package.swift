// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "RiceMathBeams",
    products: [
        .library(name: "RiceMathBeams", targets: ["RiceMathBeams"]),
        .executable(name: "RiceMathBeamsExample", targets: ["RiceMathBeamsExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathBeams", path: "Sources/CRiceMathBeams"),
        .target(name: "RiceMathBeams", dependencies: ["CRiceMathBeams"]),
        .executableTarget(name: "RiceMathBeamsExample", dependencies: ["RiceMathBeams"]),
        .testTarget(
            name: "RiceMathBeamsTests",
            dependencies: ["RiceMathBeams"],
            path: "tests/RiceMathBeamsTests"
        ),
    ],
    swiftLanguageModes: [.v6]
)
