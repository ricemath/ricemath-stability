import CRiceMathStability

/// The kind of an error that the C library reports.
public enum StabilityErrorKind: Int32, Sendable, CaseIterable {
    case invalidInput = 1
    case notFinite = 2
    case notConverged = 3
    case nullPointer = 4
    case panic = 5
    case unknownError = 6
    /// Every output of a propagate call lost its uncertainty at a seam jump.
    case jump = 7
}

/// The error of a rejected call.
public struct StabilityError: Error, Sendable, CustomStringConvertible {
    /// The kind of the error.
    public let kind: StabilityErrorKind
    /// The C status code.
    public let code: Int32
    /// The zero-based position of the input that has the fault, or nil.
    public let position: Int?
    /// The name of the input that has the fault, or an empty text.
    public let field: String
    /// The reason in plain words.
    public let reason: String

    public var description: String { "\(kind): \(field): \(reason)" }
}

/// A pair of results with the named fields k and m.
public struct KMResult<T: Sendable>: Sendable {
    public let k: T
    public let m: T
}

/// A number with a standard uncertainty. A standard uncertainty of 0 is an exact number.
public struct Measured: Sendable {
    public let value: Double
    public let stdDev: Double

    public init(_ value: Double, stdDev: Double = 0) {
        self.value = value
        self.stdDev = stdDev
    }
}

/// One output of a call with `Measured` inputs.
public struct UncertainResult: Sendable {
    /// The result. It has the same bits as the call with plain numbers.
    public let value: Double
    /// The standard uncertainty of the result.
    public let stdDev: Double
    /// The partial derivatives of the result, one for each input.
    public let gradient: [Double]
    /// The note of the C library: 0 is nothing to report.
    public let note: Int32

    /// The note as text: an empty list when there is no note.
    public var warnings: [String] {
        if note == 0 { return [] }
        let kind = note & 255
        let position = Int(note >> 8) - 1
        let name = kind == 1 ? "near_limit" : (kind == 2 ? "unavailable" : "note \(kind)")
        return [position >= 0 ? "\(name): input \(position)" : name]
    }
}

func textOf<T>(_ tuple: T) -> String {
    withUnsafeBytes(of: tuple) { raw in
        String(decoding: raw.prefix { $0 != 0 }, as: UTF8.self)
    }
}

func checkStatus(_ code: Int32, _ detail: rm_stability_error_detail) throws {
    if code == 0 { return }
    let kind = StabilityErrorKind(rawValue: rm_stability_error_kind(code)) ?? .unknownError
    let position = code >= 256 ? Int(code >> 8) - 1 : nil
    throw StabilityError(
        kind: kind, code: code, position: position,
        field: textOf(detail.field), reason: textOf(detail.reason))
}

typealias PropagateCall = (
    UnsafePointer<Double>?, UnsafePointer<Double>?, UnsafePointer<Double>?,
    UnsafeMutablePointer<Double>?, UnsafeMutablePointer<Double>?,
    UnsafeMutablePointer<Int32>?, UnsafeMutablePointer<Double>?,
    UnsafeMutablePointer<rm_stability_error_detail>?
) -> Int32

private func withCorrelation(
    _ matrix: [Double]?, _ body: (UnsafePointer<Double>?) -> Int32
) -> Int32 {
    guard let matrix else { return body(nil) }
    return matrix.withUnsafeBufferPointer { body($0.baseAddress) }
}

func runPropagate(
    _ inputs: [Measured], _ correlation: [Double]?, _ outputs: Int, _ call: PropagateCall
) throws -> [UncertainResult] {
    let count = inputs.count
    let values = inputs.map(\.value)
    let devs = inputs.map(\.stdDev)
    var outValue = [Double](repeating: 0, count: outputs)
    var outDev = [Double](repeating: 0, count: outputs)
    var outNote = [Int32](repeating: 0, count: outputs)
    var outGrad = [Double](repeating: 0, count: outputs * count)
    var detail = rm_stability_error_detail()
    let code: Int32 = values.withUnsafeBufferPointer { v in
        devs.withUnsafeBufferPointer { s in
            outValue.withUnsafeMutableBufferPointer { a in
                outDev.withUnsafeMutableBufferPointer { b in
                    outNote.withUnsafeMutableBufferPointer { c in
                        outGrad.withUnsafeMutableBufferPointer { g in
                            withCorrelation(correlation) { k in
                                call(
                                    v.baseAddress, s.baseAddress, k, a.baseAddress,
                                    b.baseAddress, c.baseAddress, g.baseAddress, &detail)
                            }
                        }
                    }
                }
            }
        }
    }
    try checkStatus(code, detail)
    return (0..<outputs).map { row in
        UncertainResult(
            value: outValue[row], stdDev: outDev[row],
            gradient: Array(outGrad[(row * count)..<((row + 1) * count)]), note: outNote[row])
    }
}
