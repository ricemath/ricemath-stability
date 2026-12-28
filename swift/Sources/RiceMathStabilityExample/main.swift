import RiceMathStability

let load = try eulerLoad(e: 200000.0, i: 1e6, lEff: 3000.0)
print("Euler load: \(load) N")
let measured = try eulerLoad(
    e: Measured(200000.0, stdDev: 20.0), i: Measured(8.0, stdDev: 0.0008),
    lEff: Measured(4.0, stdDev: 0.0004))
print("With uncertainty: \(measured.value) +- \(measured.stdDev)")
print("Warnings: \(measured.warnings)")
do {
    _ = try eulerLoad(e: 200000.0, i: 1e6, lEff: 0.0)
} catch let error as StabilityError {
    print("\(error.kind): \(error.field): \(error.reason)")
}
