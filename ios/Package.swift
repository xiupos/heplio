// swift-tools-version: 6.0

// For xtool: Playgrounds' own manifest needs AppleProductTypes, which only Apple has
import PackageDescription

let package = Package(
    name: "Heplio",
    platforms: [.iOS("26.0")],
    products: [.library(name: "Heplio", targets: ["AppModule"])],
    targets: [
        .target(
            name: "AppModule",
            path: "HeplioApp.swiftpm/Sources",
            swiftSettings: [
                .swiftLanguageMode(.v5),
                .enableUpcomingFeature("BareSlashRegexLiterals"),
            ]
        )
    ]
)
