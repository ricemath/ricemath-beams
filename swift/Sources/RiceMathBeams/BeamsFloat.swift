import CRiceMathBeams

private func cBeam(_ b: Beam<Float>) -> rm_beams_beam_f32 {
    var c = rm_beams_beam_f32()
    c.kind = b.kind
    c.args = (b.a0, b.a1, b.a2, b.a3)
    return c
}

private func cLoad(_ l: Load<Float>) -> rm_beams_load_f32 {
    var c = rm_beams_load_f32()
    c.kind = l.kind
    c.args = (l.a0, l.a1, l.a2, l.a3)
    return c
}

private func cSpan(_ s: SpanLoad<Float>) -> rm_beams_span_load_f32 {
    rm_beams_span_load_f32(length: s.length, w: s.w, p: s.p, a: s.a)
}

private func withLoaded<R>(
    _ beam: LoadedBeam<Float>,
    _ body: (UnsafePointer<rm_beams_loaded_beam_f32>) -> R
) -> R {
    let loads = beam.loads.map(cLoad)
    return loads.withUnsafeBufferPointer { buffer in
        var c = rm_beams_loaded_beam_f32()
        c.length = beam.length
        c.supports = beam.supports
        c.loads = buffer.baseAddress
        c.count = loads.count
        return withUnsafePointer(to: &c) { body($0) }
    }
}

private func withStiffness<R>(
    _ spans: [StiffnessSpan<Float>],
    _ body: (UnsafePointer<rm_beams_stiffness_span_f32>?, Int) -> R
) -> R {
    var buffers: [UnsafeMutablePointer<rm_beams_load_f32>] = []
    defer { for p in buffers { p.deallocate() } }
    var cs: [rm_beams_stiffness_span_f32] = []
    for s in spans {
        var c = rm_beams_stiffness_span_f32()
        c.length = s.length
        c.e = s.e
        c.i = s.i
        c.count = s.loads.count
        if !s.loads.isEmpty {
            let p = UnsafeMutablePointer<rm_beams_load_f32>.allocate(capacity: s.loads.count)
            p.initialize(from: s.loads.map(cLoad), count: s.loads.count)
            buffers.append(p)
            c.loads = UnsafePointer(p)
        }
        cs.append(c)
    }
    return cs.withUnsafeBufferPointer { body($0.baseAddress, cs.count) }
}

private func mapResponse(_ r: rm_beams_response_f32) -> Response<Float> {
    Response(shear: r.shear, moment: r.moment, slope: r.slope, deflection: r.deflection)
}

private func mapReactions(_ r: rm_beams_reactions_f32_t) -> Reactions<Float> {
    Reactions(forceA: r.force_a, forceB: r.force_b, momentA: r.moment_a, momentB: r.moment_b)
}

private func mapExtremes(_ r: rm_beams_extremes_f32_t) -> Extremes<Float> {
    Extremes(
        momentValue: r.moment_value, momentX: r.moment_x,
        deflectionValue: r.deflection_value, deflectionX: r.deflection_x)
}

private func mapMoving(_ r: rm_beams_moving_moment_f32) -> MovingMoment<Float> {
    MovingMoment(value: r.value, section: r.section, front: r.front)
}

extension Beams {
    // MARK: Beam types

    public static func reactions(_ beam: Beam<Float>) throws -> Reactions<Float> {
        var c = cBeam(beam)
        return mapReactions(try rmCall(rm_beams_reactions_f32_t()) { o, d in rm_beams_reactions_f32(&c, o, d) })
    }

    public static func at(_ beam: Beam<Float>, x: Float, e: Float, i: Float) throws -> Response<Float> {
        var c = cBeam(beam)
        return mapResponse(try rmCall(rm_beams_response_f32()) { o, d in rm_beams_at_f32(&c, x, e, i, o, d) })
    }

    public static func extremes(_ beam: Beam<Float>, e: Float, i: Float) throws -> Extremes<Float> {
        var c = cBeam(beam)
        return mapExtremes(try rmCall(rm_beams_extremes_f32_t()) { o, d in rm_beams_extremes_f32(&c, e, i, o, d) })
    }

    public static func searchExtremes(
        _ beam: Beam<Float>, e: Float, i: Float, couples: [Float]
    ) throws -> Extremes<Float> {
        var c = cBeam(beam)
        return mapExtremes(
            try rmCall(rm_beams_extremes_f32_t()) { o, d in
                couples.withUnsafeBufferPointer { rm_beams_search_extremes_f32(&c, e, i, $0.baseAddress, couples.count, o, d) }
            })
    }

    // MARK: Loaded beams

    public static func loadedReactions(_ beam: LoadedBeam<Float>) throws -> Reactions<Float> {
        mapReactions(try rmCall(rm_beams_reactions_f32_t()) { o, d in withLoaded(beam) { rm_beams_loaded_reactions_f32($0, o, d) } })
    }

    public static func loadedAt(
        _ beam: LoadedBeam<Float>, x: Float, e: Float, i: Float
    ) throws -> Response<Float> {
        mapResponse(try rmCall(rm_beams_response_f32()) { o, d in withLoaded(beam) { rm_beams_loaded_at_f32($0, x, e, i, o, d) } })
    }

    public static func loadedExtremes(_ beam: LoadedBeam<Float>, e: Float, i: Float) throws -> Extremes<Float> {
        mapExtremes(try rmCall(rm_beams_extremes_f32_t()) { o, d in withLoaded(beam) { rm_beams_loaded_extremes_f32($0, e, i, o, d) } })
    }

    // MARK: Influence lines

    public static func influenceReactionA(span: Float, loadX: Float) throws -> Float {
        try rmCall(Float(0)) { o, d in rm_beams_influence_reaction_a_f32(span, loadX, o, d) }
    }

    public static func influenceReactionB(span: Float, loadX: Float) throws -> Float {
        try rmCall(Float(0)) { o, d in rm_beams_influence_reaction_b_f32(span, loadX, o, d) }
    }

    public static func influenceShear(span: Float, section: Float, loadX: Float) throws -> Float {
        try rmCall(Float(0)) { o, d in rm_beams_influence_shear_f32(span, section, loadX, o, d) }
    }

    public static func influenceMoment(span: Float, section: Float, loadX: Float) throws -> Float {
        try rmCall(Float(0)) { o, d in rm_beams_influence_moment_f32(span, section, loadX, o, d) }
    }

    public static func influenceDeflection(
        span: Float, section: Float, loadX: Float, e: Float, i: Float
    ) throws -> Float {
        try rmCall(Float(0)) { o, d in rm_beams_influence_deflection_f32(span, section, loadX, e, i, o, d) }
    }

    public static func influenceSlope(
        span: Float, section: Float, loadX: Float, e: Float, i: Float
    ) throws -> Float {
        try rmCall(Float(0)) { o, d in rm_beams_influence_slope_f32(span, section, loadX, e, i, o, d) }
    }

    // MARK: General stiffness method

    public static func stiffnessSolve(
        _ spans: [StiffnessSpan<Float>], supports: [UInt32]
    ) throws -> SpanSolution<Float> {
        let r = try rmCall(rm_beams_span_solution_f32()) { o, d in
            withStiffness(spans) { p, n in
                supports.withUnsafeBufferPointer { rm_beams_stiffness_solve_f32(p, n, $0.baseAddress, supports.count, o, d) }
            }
        }
        return SpanSolution(
            forceA: r.force_a, forceB: r.force_b, momentA: r.moment_a, momentB: r.moment_b,
            deflectionA: r.deflection_a, slopeA: r.slope_a, deflectionB: r.deflection_b, slopeB: r.slope_b)
    }

    public static func stiffnessAt(
        _ spans: [StiffnessSpan<Float>], supports: [UInt32], span: Int, x: Float
    ) throws -> Response<Float> {
        mapResponse(
            try rmCall(rm_beams_response_f32()) { o, d in
                withStiffness(spans) { p, n in
                    supports.withUnsafeBufferPointer {
                        rm_beams_stiffness_at_f32(p, n, $0.baseAddress, supports.count, span, x, o, d)
                    }
                }
            })
    }

    // MARK: Moving loads

    public static func movingMaxMomentAt(
        span: Float, section: Float, axles: [Float], spacings: [Float]
    ) throws -> MovingMoment<Float> {
        mapMoving(
            try rmCall(rm_beams_moving_moment_f32()) { o, d in
                axles.withUnsafeBufferPointer { a in
                    spacings.withUnsafeBufferPointer { s in
                        rm_beams_moving_max_moment_at_f32(span, section, a.baseAddress, a.count, s.baseAddress, s.count, o, d)
                    }
                }
            })
    }

    public static func movingMaxMoment(
        span: Float, axles: [Float], spacings: [Float]
    ) throws -> MovingMoment<Float> {
        mapMoving(
            try rmCall(rm_beams_moving_moment_f32()) { o, d in
                axles.withUnsafeBufferPointer { a in
                    spacings.withUnsafeBufferPointer { s in
                        rm_beams_moving_max_moment_f32(span, a.baseAddress, a.count, s.baseAddress, s.count, o, d)
                    }
                }
            })
    }

    // MARK: Continuous beam

    public static func continuousSpanEnds(_ spans: [SpanLoad<Float>]) throws -> [SpanEnds<Float>] {
        let cs = spans.map(cSpan)
        let out = try rmCallArray(rm_beams_span_ends_f32(), count: cs.count) { o, d in
            cs.withUnsafeBufferPointer { rm_beams_continuous_span_ends_f32($0.baseAddress, cs.count, o, d) }
        }
        return out.map {
            SpanEnds(momentLeft: $0.moment_left, momentRight: $0.moment_right, shearLeft: $0.shear_left, shearRight: $0.shear_right)
        }
    }

    public static func continuousAt(
        _ spans: [SpanLoad<Float>], span: Int, x: Float, e: Float, i: Float
    ) throws -> Response<Float> {
        let cs = spans.map(cSpan)
        return mapResponse(
            try rmCall(rm_beams_response_f32()) { o, d in
                cs.withUnsafeBufferPointer { rm_beams_continuous_at_f32($0.baseAddress, cs.count, span, x, e, i, o, d) }
            })
    }

    public static func continuousExtremes(
        _ spans: [SpanLoad<Float>], e: Float, i: Float
    ) throws -> [Extremes<Float>] {
        let cs = spans.map(cSpan)
        let out = try rmCallArray(rm_beams_extremes_f32_t(), count: cs.count) { o, d in
            cs.withUnsafeBufferPointer { rm_beams_continuous_extremes_f32($0.baseAddress, cs.count, e, i, o, d) }
        }
        return out.map { mapExtremes($0) }
    }
}
