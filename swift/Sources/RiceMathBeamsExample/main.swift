import RiceMathBeams

let beam = Beam<Double>(0, 4.0, 2.0, 10.0)
let result = try Beams.reactions(beam)
print("left \(result.forceA) kN, right \(result.forceB) kN")
do {
    _ = try Beams.influenceReactionA(span: 4.0, loadX: -1.0)
} catch let error as BeamsError {
    print("\(error.kind): \(error.field): \(error.reason)")
}
