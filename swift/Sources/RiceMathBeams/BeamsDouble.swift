import CRiceMathBeams

private func cBeam(_ b: Beam<Double>) -> rm_beams_beam {
    var c = rm_beams_beam()
    c.kind = b.kind
    c.args = (b.a0, b.a1, b.a2, b.a3)
    return c
}

private func cLoad(_ l: Load<Double>) -> rm_beams_load {
    var c = rm_beams_load()
    c.kind = l.kind
    c.args = (l.a0, l.a1, l.a2, l.a3)
    return c
}

private func cSpan(_ s: SpanLoad<Double>) -> rm_beams_span_load {
    rm_beams_span_load(length: s.length, w: s.w, p: s.p, a: s.a)
}

private func withLoaded<R>(
    _ beam: LoadedBeam<Double>,
    _ body: (UnsafePointer<rm_beams_loaded_beam>) -> R
) -> R {
    let loads = beam.loads.map(cLoad)
    return loads.withUnsafeBufferPointer { buffer in
        var c = rm_beams_loaded_beam()
        c.length = beam.length
        c.supports = beam.supports
        c.loads = buffer.baseAddress
        c.count = loads.count
        return withUnsafePointer(to: &c) { body($0) }
    }
}

private func withStiffness<R>(
    _ spans: [StiffnessSpan<Double>],
    _ body: (UnsafePointer<rm_beams_stiffness_span>?, Int) -> R
) -> R {
    var buffers: [UnsafeMutablePointer<rm_beams_load>] = []
    defer { for p in buffers { p.deallocate() } }
    var cs: [rm_beams_stiffness_span] = []
    for s in spans {
        var c = rm_beams_stiffness_span()
        c.length = s.length
        c.e = s.e
        c.i = s.i
        c.count = s.loads.count
        if !s.loads.isEmpty {
            let p = UnsafeMutablePointer<rm_beams_load>.allocate(capacity: s.loads.count)
            p.initialize(from: s.loads.map(cLoad), count: s.loads.count)
            buffers.append(p)
            c.loads = UnsafePointer(p)
        }
        cs.append(c)
    }
    return cs.withUnsafeBufferPointer { body($0.baseAddress, cs.count) }
}

private func mapResponse(_ r: rm_beams_response) -> Response<Double> {
    Response(shear: r.shear, moment: r.moment, slope: r.slope, deflection: r.deflection)
}

private func mapReactions(_ r: rm_beams_reactions_t) -> Reactions<Double> {
    Reactions(forceA: r.force_a, forceB: r.force_b, momentA: r.moment_a, momentB: r.moment_b)
}

private func mapExtremes(_ r: rm_beams_extremes_t) -> Extremes<Double> {
    Extremes(
        momentValue: r.moment_value, momentX: r.moment_x,
        deflectionValue: r.deflection_value, deflectionX: r.deflection_x)
}

private func mapMoving(_ r: rm_beams_moving_moment) -> MovingMoment<Double> {
    MovingMoment(value: r.value, section: r.section, front: r.front)
}

extension Beams {
    // MARK: Beam types

    public static func reactions(_ beam: Beam<Double>) throws -> Reactions<Double> {
        var c = cBeam(beam)
        return mapReactions(try rmCall(rm_beams_reactions_t()) { o, d in rm_beams_reactions(&c, o, d) })
    }

    public static func at(_ beam: Beam<Double>, x: Double, e: Double, i: Double) throws -> Response<Double> {
        var c = cBeam(beam)
        return mapResponse(try rmCall(rm_beams_response()) { o, d in rm_beams_at(&c, x, e, i, o, d) })
    }

    public static func extremes(_ beam: Beam<Double>, e: Double, i: Double) throws -> Extremes<Double> {
        var c = cBeam(beam)
        return mapExtremes(try rmCall(rm_beams_extremes_t()) { o, d in rm_beams_extremes(&c, e, i, o, d) })
    }

    public static func searchExtremes(
        _ beam: Beam<Double>, e: Double, i: Double, couples: [Double]
    ) throws -> Extremes<Double> {
        var c = cBeam(beam)
        return mapExtremes(
            try rmCall(rm_beams_extremes_t()) { o, d in
                couples.withUnsafeBufferPointer { rm_beams_search_extremes(&c, e, i, $0.baseAddress, couples.count, o, d) }
            })
    }

    // MARK: Loaded beams

    public static func loadedReactions(_ beam: LoadedBeam<Double>) throws -> Reactions<Double> {
        mapReactions(try rmCall(rm_beams_reactions_t()) { o, d in withLoaded(beam) { rm_beams_loaded_reactions($0, o, d) } })
    }

    public static func loadedAt(
        _ beam: LoadedBeam<Double>, x: Double, e: Double, i: Double
    ) throws -> Response<Double> {
        mapResponse(try rmCall(rm_beams_response()) { o, d in withLoaded(beam) { rm_beams_loaded_at($0, x, e, i, o, d) } })
    }

    public static func loadedExtremes(_ beam: LoadedBeam<Double>, e: Double, i: Double) throws -> Extremes<Double> {
        mapExtremes(try rmCall(rm_beams_extremes_t()) { o, d in withLoaded(beam) { rm_beams_loaded_extremes($0, e, i, o, d) } })
    }

    // MARK: Influence lines

    public static func influenceReactionA(span: Double, loadX: Double) throws -> Double {
        try rmCall(0.0) { o, d in rm_beams_influence_reaction_a(span, loadX, o, d) }
    }

    public static func influenceReactionB(span: Double, loadX: Double) throws -> Double {
        try rmCall(0.0) { o, d in rm_beams_influence_reaction_b(span, loadX, o, d) }
    }

    public static func influenceShear(span: Double, section: Double, loadX: Double) throws -> Double {
        try rmCall(0.0) { o, d in rm_beams_influence_shear(span, section, loadX, o, d) }
    }

    public static func influenceMoment(span: Double, section: Double, loadX: Double) throws -> Double {
        try rmCall(0.0) { o, d in rm_beams_influence_moment(span, section, loadX, o, d) }
    }

    public static func influenceDeflection(
        span: Double, section: Double, loadX: Double, e: Double, i: Double
    ) throws -> Double {
        try rmCall(0.0) { o, d in rm_beams_influence_deflection(span, section, loadX, e, i, o, d) }
    }

    public static func influenceSlope(
        span: Double, section: Double, loadX: Double, e: Double, i: Double
    ) throws -> Double {
        try rmCall(0.0) { o, d in rm_beams_influence_slope(span, section, loadX, e, i, o, d) }
    }

    // MARK: General stiffness method

    public static func stiffnessSolve(
        _ spans: [StiffnessSpan<Double>], supports: [UInt32]
    ) throws -> SpanSolution<Double> {
        let r = try rmCall(rm_beams_span_solution()) { o, d in
            withStiffness(spans) { p, n in
                supports.withUnsafeBufferPointer { rm_beams_stiffness_solve(p, n, $0.baseAddress, supports.count, o, d) }
            }
        }
        return SpanSolution(
            forceA: r.force_a, forceB: r.force_b, momentA: r.moment_a, momentB: r.moment_b,
            deflectionA: r.deflection_a, slopeA: r.slope_a, deflectionB: r.deflection_b, slopeB: r.slope_b)
    }

    public static func stiffnessAt(
        _ spans: [StiffnessSpan<Double>], supports: [UInt32], span: Int, x: Double
    ) throws -> Response<Double> {
        mapResponse(
            try rmCall(rm_beams_response()) { o, d in
                withStiffness(spans) { p, n in
                    supports.withUnsafeBufferPointer {
                        rm_beams_stiffness_at(p, n, $0.baseAddress, supports.count, span, x, o, d)
                    }
                }
            })
    }

    // MARK: Moving loads

    public static func movingMaxMomentAt(
        span: Double, section: Double, axles: [Double], spacings: [Double]
    ) throws -> MovingMoment<Double> {
        mapMoving(
            try rmCall(rm_beams_moving_moment()) { o, d in
                axles.withUnsafeBufferPointer { a in
                    spacings.withUnsafeBufferPointer { s in
                        rm_beams_moving_max_moment_at(span, section, a.baseAddress, a.count, s.baseAddress, s.count, o, d)
                    }
                }
            })
    }

    public static func movingMaxMoment(
        span: Double, axles: [Double], spacings: [Double]
    ) throws -> MovingMoment<Double> {
        mapMoving(
            try rmCall(rm_beams_moving_moment()) { o, d in
                axles.withUnsafeBufferPointer { a in
                    spacings.withUnsafeBufferPointer { s in
                        rm_beams_moving_max_moment(span, a.baseAddress, a.count, s.baseAddress, s.count, o, d)
                    }
                }
            })
    }

    // MARK: Continuous beam

    public static func continuousSpanEnds(_ spans: [SpanLoad<Double>]) throws -> [SpanEnds<Double>] {
        let cs = spans.map(cSpan)
        let out = try rmCallArray(rm_beams_span_ends(), count: cs.count) { o, d in
            cs.withUnsafeBufferPointer { rm_beams_continuous_span_ends($0.baseAddress, cs.count, o, d) }
        }
        return out.map {
            SpanEnds(momentLeft: $0.moment_left, momentRight: $0.moment_right, shearLeft: $0.shear_left, shearRight: $0.shear_right)
        }
    }

    public static func continuousAt(
        _ spans: [SpanLoad<Double>], span: Int, x: Double, e: Double, i: Double
    ) throws -> Response<Double> {
        let cs = spans.map(cSpan)
        return mapResponse(
            try rmCall(rm_beams_response()) { o, d in
                cs.withUnsafeBufferPointer { rm_beams_continuous_at($0.baseAddress, cs.count, span, x, e, i, o, d) }
            })
    }

    public static func continuousExtremes(
        _ spans: [SpanLoad<Double>], e: Double, i: Double
    ) throws -> [Extremes<Double>] {
        let cs = spans.map(cSpan)
        let out = try rmCallArray(rm_beams_extremes_t(), count: cs.count) { o, d in
            cs.withUnsafeBufferPointer { rm_beams_continuous_extremes($0.baseAddress, cs.count, e, i, o, d) }
        }
        return out.map { mapExtremes($0) }
    }
}
