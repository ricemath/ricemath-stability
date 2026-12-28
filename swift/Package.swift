// swift-tools-version:6.0
import PackageDescription

let package = Package(
    name: "RiceMathStability",
    products: [
        .library(name: "RiceMathStability", targets: ["RiceMathStability"]),
        .executable(name: "RiceMathStabilityExample", targets: ["RiceMathStabilityExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathStability", path: "Sources/CRiceMathStability"),
        .target(name: "RiceMathStability", dependencies: ["CRiceMathStability"]),
        .executableTarget(
            name: "RiceMathStabilityExample",
            dependencies: ["RiceMathStability"]),
        .testTarget(
            name: "RiceMathStabilityTests",
            dependencies: ["RiceMathStability"],
            path: "tests/RiceMathStabilityTests"),
    ],
    swiftLanguageModes: [.v6]
)
