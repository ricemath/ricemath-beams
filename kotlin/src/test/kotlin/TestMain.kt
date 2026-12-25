// Copyright (c) 2026 Kevin J. Rice. Kotlin tests: run with one test name (coverage, replay, errors, page).
// Run from the repository root. A failed test throws an exception and the process ends with a non-zero code.
import com.ricemath.beams.kotlin.*
import java.io.File

private val BEAMS = listOf("simple_point", "simple_uniform", "simple_partial_uniform",
    "simple_triangular", "simple_couple", "simple_end_moments", "cantilever_point", "cantilever_uniform",
    "cantilever_end_couple", "cantilever_partial_uniform", "cantilever_triangular", "fixed_point",
    "fixed_uniform", "propped_point", "propped_uniform", "overhang_point", "overhang_uniform")

private fun check(ok: Boolean, text: () -> String) { if (!ok) throw AssertionError(text()) }

private fun camel(name: String): String {
    val words = name.split("_")
    return words[0] + words.drop(1).joinToString("") { it.replaceFirstChar(Char::uppercase) }
}

/** Given the C headers, each function has a Kotlin call or a named reason in docs/language-coverage.md. */
private fun coverage() {
    val header = File("capi/include").listFiles { f -> f.name.startsWith("ricemath_beams") && f.name.endsWith(".h") }!!
        .sortedBy { it.name }.joinToString("\n") { it.readText() }
    val names = Regex("""\b(rm_beams_[a-z0-9_]+)\s*\(""").findAll(header).map { it.groupValues[1] }.toSortedSet()
    check(names.isNotEmpty()) { "No function found in the C headers" }
    val source = File("kotlin/src/main/kotlin/com/ricemath/beams/kotlin").walkTopDown()
        .filter { it.extension == "kt" }.joinToString("\n") { it.readText() }.lines()
    val table = File("docs/language-coverage.md").readLines().filter { it.startsWith("|") }
        .map { row -> row.split("|").map { it.trim() } }
    var calls = 0
    var reasons = 0
    for (c in names) {
        var base = c.removePrefix("rm_beams_")
        val single = "_f32" in base
        base = base.replace("_f32", "")
        val uncertain = base.endsWith("_u")
        val propagate = base.endsWith("_propagate")
        base = base.removeSuffix("_u").removeSuffix("_propagate")
        val fn = when {
            propagate -> if (base.startsWith("influence_")) "influencePropagate" else camel(base) + "Propagate"
            else -> camel(base)
        }
        val found = source.any { line ->
            line.startsWith("fun $fn(") && line.contains("J.$fn(") &&
                (line.contains("Float") || line.contains("F32")) == single &&
                line.contains("Measured") == uncertain
        }
        if (found) { calls++; continue }
        val reason = table.any { it.size > 4 && it[1] == "Kotlin" && it[2] == c && it[3].length > 10 }
        check(reason) { "No Kotlin call and no reason in docs/language-coverage.md for $c" }
        reasons++
    }
    println("Kotlin header coverage: ${names.size} functions, $calls with a call, $reasons with a reason")
}

private fun bitsOf(x: DoubleArray) = if (x.isEmpty()) "-" else x.joinToString(",") { "%016x".format(it.toRawBits()) }

/** Given the replay data, each Kotlin result has the bits of the native result. */
private fun replay(path: String) {
    var count = 0
    var end = -1
    for (line in File(path).readLines()) {
        if (line.startsWith("END ")) { end = line.substring(4).toInt(); continue }
        if (line.isBlank()) continue
        val row = line.split("\t")
        check(row.size == 9 && row[0] == "R") { line }
        val a = if (row[5] == "-") DoubleArray(0) else row[5].split(",").map { java.lang.Double.longBitsToDouble(java.lang.Long.parseUnsignedLong(it, 16)) }.toDoubleArray()
        try {
            val value = if (row[1] == "f32") replayF32(row[2], row[3], a) else replay(row[2], row[3], a)
            check(row[6] == "0") { "Expected error: $line" }
            check(bitsOf(value) == row[7]) { "$line\ngot ${bitsOf(value)}" }
        } catch (ex: BeamsException) {
            check((ex.detail().code() and 255) == row[6].toInt()) { "$line: $ex" }
            check(row[8] == "-" || row[8] == ex.field) { "$line: $ex" }
        }
        count++
    }
    check(end == count && count >= 1000) { "Incomplete replay: $count / $end" }
    println("Kotlin replay: $count rows compared, identical native bits and error kinds")
}

/** Given inputs that the library rejects, the Kotlin error has the kind and the fields and the process goes on. */
private fun errors() {
    val bad = runCatching { influenceReactionA(4.0, -1.0) }.exceptionOrNull()
    check(bad is BeamsException) { "Expected BeamsException, got $bad" }
    check(bad.errorKind == ErrorKind.INVALID_INPUT && bad.field.isNotEmpty() && bad.reason.isNotEmpty()) { "Error fields: $bad" }
    val std = runCatching { measured(1.0, -1.0) }.exceptionOrNull()
    check(std is BeamsException && std.field == "std_dev") { "Expected std_dev error, got $std" }
    val span = runCatching { reactions(beam(1, -4.0, 2.0)) }.exceptionOrNull()
    check(span is BeamsException && span.errorKind == ErrorKind.INVALID_INPUT) { "Expected span error, got $span" }
    val mismatch = runCatching { movingMaxMoment(4.0, doubleArrayOf(1.0, 2.0), DoubleArray(0)) }.exceptionOrNull()
    check(mismatch is BeamsException) { "Expected a length error, got $mismatch" }
    val ok = reactions(beam(kind = 1, a0 = 4.0, a1 = 10.0))
    check(ok.forceA() > 0.0 && ok.forceB() > 0.0) { "The process must go on after an error" }
    check(version().isNotEmpty() && kindName(0).isNotEmpty()) { "Name functions" }
    println("Kotlin errors: kind, field and reason read; the process went on")
}

/** Given the user page, it names Kotlin, the Java limits and each function. */
private fun page() {
    val page = File("kotlin/README.md").readText()
    for (word in listOf("Java 22", "Android", "## Release notes", "## Install", "kotlinc", "javac")) check(word in page) { "Page lacks: $word" }
    for (bad in listOf("Maven Central", "Packagist", "NuGet", "under construction")) {
        check(bad !in page.replace("not on Maven Central", "")) { "Page must not say: $bad" }
    }
    val uc = File("docs/pages/under-construction.md").readText()
    check("## Kotlin" !in uc) { "Kotlin is still under construction" }
    val source = File("kotlin/src/main/kotlin/com/ricemath/beams/kotlin/Beams.kt").readLines()
    val funs = source.filter { it.startsWith("fun ") }.map { it.substringAfter("fun ").substringBefore("(") }.toSortedSet()
    for (f in funs) check("`$f(" in page || "`$f`" in page) { "Function missing from the page table: $f" }
    println("Kotlin page: ${funs.size} functions on the page")
}

fun main(args: Array<String>) {
    when (args.firstOrNull()) {
        "coverage" -> coverage()
        "replay" -> replay(args.getOrNull(1) ?: throw AssertionError("Give the replay file"))
        "errors" -> errors()
        "page" -> page()
        else -> throw AssertionError("Give one test name: coverage, replay, errors or page")
    }
}

private fun flat(r: Reactions) = doubleArrayOf(r.forceA().toDouble(), r.forceB().toDouble(), r.momentA().toDouble(), r.momentB().toDouble())
private fun flat(r: Response) = doubleArrayOf(r.shear().toDouble(), r.moment().toDouble(), r.slope().toDouble(), r.deflection().toDouble())
private fun flat(r: Extremes) = doubleArrayOf(r.momentValue().toDouble(), r.momentX().toDouble(), r.deflectionValue().toDouble(), r.deflectionX().toDouble())
private fun flat(r: SpanEnds) = doubleArrayOf(r.momentLeft().toDouble(), r.momentRight().toDouble(), r.shearLeft().toDouble(), r.shearRight().toDouble())

private fun replay(fn: String, what: String, a: DoubleArray): DoubleArray {
    fun n(k: Int): Double = a[k]
    fun slice(from: Int, to: Int): DoubleArray = DoubleArray(to - from) { a[from + it] }
    val kind = BEAMS.indexOf(fn)
    if (kind >= 0) {
        val extra = when (what) { "at" -> 3; "extremes" -> 2; else -> 0 }
        val off = a.size - extra
        val p = DoubleArray(4) { if (it < off) a[it] else 0.0 }
        val b = beam(kind, p[0], p[1], p[2], p[3])
        return when (what) {
            "new" -> { reactions(b); DoubleArray(0) }
            "reactions" -> flat(reactions(b))
            "at" -> flat(at(b, n(off), n(off + 1), n(off + 2)))
            "extremes" -> flat(extremes(b, n(off), n(off + 1)))
            else -> throw AssertionError("Unmapped replay: $fn $what")
        }
    }
    if (fn.startsWith("loaded_beam")) {
        val start = if (fn == "loaded_beam_supports") 1 else 0
        val count = a[start + 1].toInt()
        val loads = Array(count) { k ->
            val p = start + 2 + 5 * k
            load(a[p].toInt(), n(p + 1), n(p + 2), n(p + 3), n(p + 4))
        }
        val b = loadedBeam(n(start), if (start == 1) a[0].toInt() else 0, loads)
        val off = start + 2 + 5 * count
        return when (what) {
            "new" -> { loadedReactions(b); DoubleArray(0) }
            "reactions" -> flat(loadedReactions(b))
            "at" -> flat(loadedAt(b, n(off), n(off + 1), n(off + 2)))
            "extremes" -> flat(loadedExtremes(b, n(off), n(off + 1)))
            else -> throw AssertionError("Unmapped replay: $fn $what")
        }
    }
    if (fn.startsWith("influence_")) {
        val v = when (fn) {
            "influence_reaction_a" -> influenceReactionA(n(0), n(1))
            "influence_reaction_b" -> influenceReactionB(n(0), n(1))
            "influence_shear" -> influenceShear(n(0), n(1), n(2))
            "influence_moment" -> influenceMoment(n(0), n(1), n(2))
            "influence_deflection" -> influenceDeflection(n(0), n(1), n(2), n(3), n(4))
            "influence_slope" -> influenceSlope(n(0), n(1), n(2), n(3), n(4))
            else -> throw AssertionError("Unmapped replay: $fn")
        }
        return doubleArrayOf(v.toDouble())
    }
    if (fn.startsWith("moving_")) {
        val at = fn.endsWith("_at")
        val lead = if (at) 2 else 1
        val count = a[lead].toInt()
        val spacings = a[lead + 1].toInt()
        val axles = slice(lead + 2, lead + 2 + count)
        val gaps = slice(lead + 2 + count, lead + 2 + count + spacings)
        val r = if (at) movingMaxMomentAt(n(0), n(1), axles, gaps) else movingMaxMoment(n(0), axles, gaps)
        return doubleArrayOf(r.value().toDouble(), r.section().toDouble(), r.front().toDouble())
    }
    if (fn.startsWith("continuous_")) {
        val count = a[0].toInt()
        val spans = Array(count) { k -> spanLoad(n(1 + 4 * k), n(2 + 4 * k), n(3 + 4 * k), n(4 + 4 * k)) }
        if (fn == "continuous_span_ends") return continuousSpanEnds(spans).flatMap { flat(it).toList() }.toDoubleArray()
        val off = 1 + count * 4
        return flat(continuousAt(spans, a[off].toLong(), n(off + 1), n(off + 2), n(off + 3)))
    }
    throw AssertionError("Unmapped replay: $fn")
}

private fun flatF32(r: ReactionsF32) = doubleArrayOf(r.forceA().toDouble(), r.forceB().toDouble(), r.momentA().toDouble(), r.momentB().toDouble())
private fun flatF32(r: ResponseF32) = doubleArrayOf(r.shear().toDouble(), r.moment().toDouble(), r.slope().toDouble(), r.deflection().toDouble())
private fun flatF32(r: ExtremesF32) = doubleArrayOf(r.momentValue().toDouble(), r.momentX().toDouble(), r.deflectionValue().toDouble(), r.deflectionX().toDouble())
private fun flatF32(r: SpanEndsF32) = doubleArrayOf(r.momentLeft().toDouble(), r.momentRight().toDouble(), r.shearLeft().toDouble(), r.shearRight().toDouble())

private fun replayF32(fn: String, what: String, a: DoubleArray): DoubleArray {
    fun n(k: Int): Float = a[k].toFloat()
    fun slice(from: Int, to: Int): FloatArray = FloatArray(to - from) { a[from + it].toFloat() }
    val kind = BEAMS.indexOf(fn)
    if (kind >= 0) {
        val extra = when (what) { "at" -> 3; "extremes" -> 2; else -> 0 }
        val off = a.size - extra
        val p = FloatArray(4) { if (it < off) a[it].toFloat() else 0f }
        val b = beamF32(kind, p[0], p[1], p[2], p[3])
        return when (what) {
            "new" -> { reactions(b); DoubleArray(0) }
            "reactions" -> flatF32(reactions(b))
            "at" -> flatF32(at(b, n(off), n(off + 1), n(off + 2)))
            "extremes" -> flatF32(extremes(b, n(off), n(off + 1)))
            else -> throw AssertionError("Unmapped replay: $fn $what")
        }
    }
    if (fn.startsWith("loaded_beam")) {
        val start = if (fn == "loaded_beam_supports") 1 else 0
        val count = a[start + 1].toInt()
        val loads = Array(count) { k ->
            val p = start + 2 + 5 * k
            loadF32(a[p].toInt(), n(p + 1), n(p + 2), n(p + 3), n(p + 4))
        }
        val b = loadedBeamF32(n(start), if (start == 1) a[0].toInt() else 0, loads)
        val off = start + 2 + 5 * count
        return when (what) {
            "new" -> { loadedReactions(b); DoubleArray(0) }
            "reactions" -> flatF32(loadedReactions(b))
            "at" -> flatF32(loadedAt(b, n(off), n(off + 1), n(off + 2)))
            "extremes" -> flatF32(loadedExtremes(b, n(off), n(off + 1)))
            else -> throw AssertionError("Unmapped replay: $fn $what")
        }
    }
    if (fn.startsWith("influence_")) {
        val v = when (fn) {
            "influence_reaction_a" -> influenceReactionA(n(0), n(1))
            "influence_reaction_b" -> influenceReactionB(n(0), n(1))
            "influence_shear" -> influenceShear(n(0), n(1), n(2))
            "influence_moment" -> influenceMoment(n(0), n(1), n(2))
            "influence_deflection" -> influenceDeflection(n(0), n(1), n(2), n(3), n(4))
            "influence_slope" -> influenceSlope(n(0), n(1), n(2), n(3), n(4))
            else -> throw AssertionError("Unmapped replay: $fn")
        }
        return doubleArrayOf(v.toDouble())
    }
    if (fn.startsWith("moving_")) {
        val at = fn.endsWith("_at")
        val lead = if (at) 2 else 1
        val count = a[lead].toInt()
        val spacings = a[lead + 1].toInt()
        val axles = slice(lead + 2, lead + 2 + count)
        val gaps = slice(lead + 2 + count, lead + 2 + count + spacings)
        val r = if (at) movingMaxMomentAt(n(0), n(1), axles, gaps) else movingMaxMoment(n(0), axles, gaps)
        return doubleArrayOf(r.value().toDouble(), r.section().toDouble(), r.front().toDouble())
    }
    if (fn.startsWith("continuous_")) {
        val count = a[0].toInt()
        val spans = Array(count) { k -> spanLoadF32(n(1 + 4 * k), n(2 + 4 * k), n(3 + 4 * k), n(4 + 4 * k)) }
        if (fn == "continuous_span_ends") return continuousSpanEnds(spans).flatMap { flatF32(it).toList() }.toDoubleArray()
        val off = 1 + count * 4
        return flatF32(continuousAt(spans, a[off].toLong(), n(off + 1), n(off + 2), n(off + 3)))
    }
    throw AssertionError("Unmapped replay: $fn")
}
