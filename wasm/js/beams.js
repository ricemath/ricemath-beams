// @generated number-form sections; remaining code is handwritten.
// JavaScript wrapper of the ricemath-beams WebAssembly module. See docs/wasm.md.
// It computes nothing: every number comes from the module.

/**
 * Status codes of the module.
 * @type {Readonly<Record<string, number>>}
 */
export const STATUS = Object.freeze({
  OK: 0,
  INVALID_INPUT: 1,
  LENGTH_MISMATCH: 2,
  NO_VALUE: 3,
  NULL_POINTER: 4,
  PANIC: 5,
  UNKNOWN_ERROR: 6,
  BAD_CALL: 100,
});

/** A failed call: the status of the module and its error record. */
export class BeamsError extends Error {
  /**
   * @param {{status: number, code: string, input?: string, reason?: string,
   *   expected?: number, found?: number}} record
   */
  constructor({ status, code, input = "", reason = "", expected = 0, found = 0 }) {
    const detail = [input, reason].filter((text) => text !== "").join(" ");
    super(`${code} (status ${status})${detail === "" ? "" : `: ${detail}`}`);
    /** @type {string} */
    this.name = "BeamsError";
    /** @type {number} */
    this.status = status;
    /** @type {string} */
    this.code = code;
    /** @type {string} */
    this.input = input;
    /** @type {string} */
    this.reason = reason;
    /** @type {number} */
    this.expected = expected;
    /** @type {number} */
    this.found = found;
  }
}

/** Check a signed 64-bit integer without converting it to a number.
 * @param {unknown} value
 * @returns {bigint}
 */
function int64(value) {
  if (typeof value !== "bigint") throw new TypeError("expected a bigint");
  if (value < -(1n << 63n) || value >= (1n << 63n)) throw new RangeError("outside signed i64 range");
  return value;
}

/** Round a ratio once, with ties to even, using integer arithmetic before conversion.
 * @param {bigint} numerator
 * @param {bigint} denominator
 */
function roundedRatio(numerator, denominator) {
  if (denominator === 0n) throw new RangeError("denominator must be nonzero");
  const negative = (numerator < 0n) !== (denominator < 0n);
  const n = numerator < 0n ? -numerator : numerator;
  const d = denominator < 0n ? -denominator : denominator;
  if (n === 0n) return 0;
  if (n % d === 0n && BigInt(Number(n / d)) !== n / d)
    throw new RangeError("integer is not exactly representable in f64");
  let exponent = n.toString(2).length - d.toString(2).length;
  if (exponent >= 0 ? n < (d << BigInt(exponent)) : (n << BigInt(-exponent)) < d) exponent--;
  const shift = 52 - exponent;
  const top = shift >= 0 ? n << BigInt(shift) : n;
  const bottom = shift >= 0 ? d : d << BigInt(-shift);
  let mantissa = top / bottom;
  const twiceRemainder = 2n * (top % bottom);
  if (twiceRemainder > bottom || (twiceRemainder === bottom && mantissa % 2n !== 0n)) mantissa++;
  const result = Number(mantissa) * 2 ** (exponent - 52);
  return negative ? -result : result;
}

/** Convert the numeric leaves of an existing argument, preserving structure and enum names.
 * @param {unknown} value
 * @param {"single" | "ratio" | "integer"} mode
 * @param {string} [field]
 * @returns {unknown}
 */
function formInput(value, mode, field = "") {
  if (Array.isArray(value) || ArrayBuffer.isView(value))
    return Array.from(/** @type {ArrayLike<unknown>} */ (value), x => formInput(x, mode));
  if (typeof value === "string" && field === "support") return value;
  if (mode === "single" && typeof value === "number") {
    const single = Math.fround(value);
    if (!Number.isFinite(single)) throw new RangeError("input must be finite and within f32 range");
    return single;
  }
  if (typeof value === "object" && value !== null) {
    if ("num" in value || "den" in value) {
      if (mode !== "ratio") throw new TypeError("expected a bigint");
      const pair = /** @type {{num: unknown, den: unknown}} */ (value);
      return roundedRatio(int64(pair.num), int64(pair.den));
    }
    return Object.fromEntries(Object.entries(value).map(([key, item]) => [key, formInput(item, mode, key)]));
  }
  if (mode === "single") throw new TypeError("expected a number");
  return roundedRatio(int64(value), 1n);
}

/** Invoke the established native kernel with converted arguments.
 * @param {unknown} method
 * @param {unknown[]} args
 * @param {"single" | "ratio" | "integer"} mode
 * @returns {unknown}
 */
function numberForm(method, args, mode) {
  const call = /** @type {(...args: unknown[]) => unknown} */ (method);
  return call(...args.map(value => formInput(value, mode)));
}

// The index of a name in these lists is its code in the module.
const WHATS = ["new", "reactions", "at", "extremes", "value"];
const CHECK_SUPPORTS = ["simple", "cantilever", "fixed", "propped"];
const SUPPORTS = ["simple-simple", "fixed-free", "fixed-fixed", "fixed-simple"];
const LOADS = ["point", "couple", "distributed"];
const NODES = ["free", "pinned", "fixed"];

/**
 * Bytes up to the first 0 byte, as text.
 * @param {Uint8Array} bytes
 */
function text(bytes) {
  const end = bytes.indexOf(0);
  return new TextDecoder().decode(bytes.slice(0, end < 0 ? bytes.length : end));
}

// The file name of the module in the npm package, next to this file.
const WASM_FILE = "beams.wasm";

/**
 * The bytes of the packaged module: readFile in Node, fetch in a browser.
 * @returns {Promise<BufferSource>}
 */
async function packagedBytes() {
  const url = new URL(WASM_FILE, import.meta.url);
  if (url.protocol === "file:") {
    // Variable specifiers keep browser bundlers and the type check free of Node modules.
    const fsName = "node:fs/promises";
    const urlName = "node:url";
    const { readFile } = await import(fsName);
    const { fileURLToPath } = await import(urlName);
    const file = /** @type {Uint8Array} */ (await readFile(fileURLToPath(url)));
    // A copy has the buffer type ArrayBuffer, which BufferSource accepts in old and new compilers.
    return new Uint8Array(file);
  }
  const response = await fetch(url);
  if (!response.ok) throw new Error(`cannot fetch ${url.href}: HTTP ${response.status}`);
  return response.arrayBuffer();
}

/**
 * Instantiate the module.
 * @param {BufferSource | WebAssembly.Module} [source] the `.wasm` bytes or module;
 *   with no argument, the `beams.wasm` file packaged next to this file
 * @returns {Promise<import("./beams.js").Beams>}
 *   the type `Beams` of beams.d.ts
 */
export async function load(source) {
  const input = source === undefined ? await packagedBytes() : source;
  const module = input instanceof WebAssembly.Module ? input : await WebAssembly.compile(input);
  const instance = await WebAssembly.instantiate(module, {});
  // These exports are the ABI of the ricemath-beams module.
  const wasm = /** @type {WebAssembly.Exports & {
   *   memory: WebAssembly.Memory,
   *   rm_beams_wasm_status_name: (status: number) => number,
   *   rm_beams_wasm_version: () => number,
   *   rm_beams_wasm_function_count: () => number,
   *   rm_beams_wasm_function_name: (index: number) => number,
   *   rm_beams_wasm_error_ptr: () => number,
   *   rm_beams_wasm_args: (length: number) => number,
   *   rm_beams_wasm_result_len: () => number,
   *   rm_beams_wasm_result_ptr: () => number,
   *   rm_beams_wasm_call: (index: number, operation: number) => number,
   *   rm_beams_wasm_call_f32: (index: number, operation: number) => number
   * }} */ (instance.exports);

  // A nul-terminated text of the module.
  /** @param {number} address */
  const cstring = (address) => {
    const start = address >>> 0;
    return text(new Uint8Array(wasm.memory.buffer).subarray(start));
  };
  /** @param {number} status */
  const statusName = (status) => cstring(wasm.rm_beams_wasm_status_name(status));
  const version = cstring(wasm.rm_beams_wasm_version());
  const functionNames = Object.freeze(
    Array.from({ length: wasm.rm_beams_wasm_function_count() }, (_, number) =>
      cstring(wasm.rm_beams_wasm_function_name(number)),
    ),
  );
  const kinds = Object.freeze(functionNames.slice(0, 17));
  const badCallName = statusName(STATUS.BAD_CALL);

  /** @param {string} reason */
  const badCall = (reason) =>
    new BeamsError({ status: STATUS.BAD_CALL, code: badCallName, reason });

  // The error record of the last call.
  /** @param {number} status */
  const failure = (status) => {
    const code = statusName(status);
    const address = wasm.rm_beams_wasm_error_ptr() >>> 0;
    const view = new DataView(wasm.memory.buffer, address, 128);
    const bytes = new Uint8Array(wasm.memory.buffer, address, 128);
    return new BeamsError({
      status: view.getInt32(16, true),
      code,
      input: text(bytes.subarray(20, 48)),
      reason: text(bytes.subarray(48, 128)),
      expected: Number(view.getBigUint64(0, true)),
      found: Number(view.getBigUint64(8, true)),
    });
  };

  // The index of `value` in `list`, or a bad call.
  /**
   * @param {readonly string[]} list
   * @param {string} value
   * @param {string} label
   */
  const codeOf = (list, value, label) => {
    const code = list.indexOf(value);
    if (code < 0) throw badCall(`unknown ${label}`);
    return code;
  };

  // The five numbers of one load.
  /** @param {import("./beams.js").LoadSpec} item */
  const loadValues = (item) => {
    const code = codeOf(LOADS, item.kind, "load kind");
    if (item.kind === "point") return [code, item.a, item.p, 0, 0];
    if (item.kind === "couple") return [code, item.a, item.m, 0, 0];
    return [code, item.a1, item.a2, item.w1, item.w2];
  };
  /**
   * @param {import("./beams.js").Functions["call"]} call
   * @returns {import("./beams.js").StiffnessFunctions}
   */
  const stiffness = (call) => {
    /** @type {(spans: import("./beams.js").StiffnessSpan[], supports: import("./beams.js").NodeSupport[]) => number[]} */
    const pack = (spans, supports) => [
      spans.length,
      ...Array.from(spans, ({ length, e, i, loads }) => [length, e, i, loads.length, ...Array.from(loads, loadValues).flat()]).flat(),
      supports.length,
      ...Array.from(supports, (node) => codeOf(NODES, node, "node support")),
    ];
    return {
      stiffnessSolve: (spans, supports) => {
        const all = call("stiffness_solve", "value", pack(spans, supports));
        return Array.from({ length: all.length / 8 }, (_, k) => {
          const [forceA, forceB, momentA, momentB, deflectionA, slopeA, deflectionB, slopeB] = all.subarray(8 * k);
          return { ends: { forceA, forceB, momentA, momentB }, deflectionA, slopeA, deflectionB, slopeB };
        });
      },
      stiffnessAt: (spans, supports, span, x) => {
        const [shear, moment, slope, deflection] = call("stiffness_at", "value", [...pack(spans, supports), span, x]);
        return { shear, moment, slope, deflection };
      },
    };
  };

  // The named members for one precision; `run` is the name of the call export.
  /**
   * @param {"rm_beams_wasm_call" | "rm_beams_wasm_call_f32"} run
   * @returns {import("./beams.js").Functions}
   */
  const precision = (run) => {
    /** @type {import("./beams.js").Functions["call"]} */
    const call = (name, what, args) => {
      const number = codeOf(functionNames, name, "function");
      const operation = codeOf(WHATS, what, "operation");
      const address = wasm.rm_beams_wasm_args(args.length) >>> 0;
      if (address === 0) throw badCall("too many arguments");
      new Float64Array(wasm.memory.buffer, address, args.length).set(args);
      const status = wasm[run](number, operation);
      if (status !== STATUS.OK) throw failure(status);
      const length = wasm.rm_beams_wasm_result_len() >>> 0;
      const result = wasm.rm_beams_wasm_result_ptr() >>> 0;
      return new Float64Array(wasm.memory.buffer, result, length).slice();
    };

    /**
     * @param {string} name
     * @param {number} operation
     * @param {ArrayLike<number | import("./beams.js").Measured>} inputs
     * @param {string[]} fields
     */
    const uncertain = (name, operation, inputs, fields) => {
      /** @type {number[]} */
      const values = [];
      /** @type {number[]} */
      const deviations = [];
      for (const input of Array.from(inputs)) {
        if (typeof input === "number") { values.push(input); deviations.push(0); continue; }
        if (input?.constructor?.name === "Uncertain") throw badCall("Uncertain correlations would be lost; use independent measured records");
        if (input === null || typeof input !== "object" || typeof input.value !== "number" || typeof input.stdDev !== "number") throw badCall("expected { value, stdDev } measured record");
        if (!Number.isFinite(input.stdDev) || input.stdDev < 0) throw badCall("std_dev must be finite and nonnegative");
        values.push(input.value); deviations.push(input.stdDev);
      }
      const n = values.length;
      if (run.endsWith("_f32")) {
        for (let k = 0; k < n; k++) { values[k] = Math.fround(values[k]); deviations[k] = Math.fround(deviations[k]); }
      }
      const address = wasm.rm_beams_wasm_args(2 * n) >>> 0;
      new Float64Array(wasm.memory.buffer, address, 2 * n).set([...values, ...deviations]);
      const status = wasm[run](codeOf(functionNames, name, "function"), operation + 10);
      if (status !== 0) throw failure(status);
      const data = new Float64Array(wasm.memory.buffer, wasm.rm_beams_wasm_result_ptr() >>> 0, wasm.rm_beams_wasm_result_len()).slice();
      const inputNames = name.startsWith("influence_") ? (n === 2 ? ["span", "load_x"] : ["span", "section", "load_x", "e", "i"]) :
        [name.startsWith("cantilever") ? "length" : "span", ...(name.endsWith("point") ? ["a", "p"] : name === "simple_end_moments" ? ["ma", "mb"] : [name.endsWith("couple") ? "m" : "w"]), ...(operation === 2 ? ["x", "e", "i"] : operation === 3 ? ["e", "i"] : [])];
      let seam = "";
      const near = (/** @type {number} */ gap, /** @type {number} */ sigma) => sigma > 0 && Math.abs(gap) <= 2 * sigma;
      if (name.startsWith("influence_") && n >= 3 && near(values[2] - values[1], Math.hypot(deviations[1], deviations[2]))) seam = "load_x - section";
      if (name.endsWith("point") && operation === 2 && near(values[3] - values[1], Math.hypot(deviations[3], deviations[1]))) seam = "x - a";
      if (name === "simple_point" && operation === 3 && near(values[0] - 2 * values[1], Math.hypot(deviations[0], 2 * deviations[1]))) seam = "span - 2 a";
      const limitNames = inputNames.filter((input, k) => {
        if (["span", "length", "e", "i"].includes(input)) return deviations[k] > 0 && values[k] <= 2 * deviations[k];
        if (["a", "x", "section", "load_x"].includes(input)) return (deviations[k] > 0 && values[k] <= 2 * deviations[k]) || (Math.hypot(deviations[0], deviations[k]) > 0 && values[0] - values[k] <= 2 * Math.hypot(deviations[0], deviations[k]));
        return false;
      });
      /** @type {Record<string, unknown>} */
      const result = {};
      /** @type {string[]} */
      const warnings = [];
      /** @type {Record<string, string>} */
      const unavailable = {};
      fields.forEach((field, k) => {
        const offset = k * (n + 3), note = data[offset + 2];
        const input = seam || inputNames[(note >>> 8) - 1] || "input";
        if ((note & 255) === 2) { result[field] = null; unavailable[field] = `jump near ${input}`; return; }
        if ((note & 255) === 1) {
          const message = `near_limit: ${input}`;
          if (!warnings.includes(message)) { warnings.push(message); console.warn(message); }
        }
        result[field] = {value: data[offset], stdDev: data[offset + 1], gradient: Array.from(data.subarray(offset + 3, offset + 3 + n))};
      });
      for (const input of limitNames) {
        const message = `near_limit: ${input}`;
        if (!warnings.includes(message)) { warnings.push(message); console.warn(message); }
      }
      if (fields.length === 1) return {.../** @type {object} */ (result.value), warnings, unavailable};
      if (operation === 3) return {moment: {value: result.momentValue, x: result.momentX}, deflection: {value: result.deflectionValue, x: result.deflectionX}, warnings, unavailable};
      return {...result, warnings, unavailable};
    };
    /**
     * @template F
     * @param {F} plain
     * @param {(args: unknown[]) => unknown} measured
     * @param {(args: unknown[]) => boolean} numeric
     * @returns {F}
     */
    const overload = (plain, measured, numeric) => /** @type {F} */ (/** @type {unknown} */ ((/** @type {unknown[]} */ ...args) => numeric(args) ? /** @type {(...a: unknown[]) => unknown} */ (/** @type {unknown} */ (plain))(...args) : measured(args)));
    /** @type {import("./beams.js").Functions["call"]} */
    const kindCall = (kind, what, args) => {
      codeOf(kinds, kind, "beam kind");
      return call(kind, what, args);
    };
    /** @param {Float64Array} values */
    const reactionsOf = ([forceA, forceB, momentA, momentB]) => ({
      forceA,
      forceB,
      momentA,
      momentB,
    });
    /** @param {Float64Array} values */
    const responseOf = ([shear, moment, slope, deflection]) => ({
      shear,
      moment,
      slope,
      deflection,
    });
    /** @param {Float64Array} values */
    const extremesOf = ([moment, momentX, deflection, deflectionX]) => ({
      moment: { value: moment, x: momentX },
      deflection: { value: deflection, x: deflectionX },
    });
    /** @param {Float64Array} values */
    const movingOf = ([value, section, front]) => ({ value, section, front });

    /**
     * @param {import("./beams.js").What} what
     * @param {number} length
     * @param {import("./beams.js").SupportName} supports
     * @param {import("./beams.js").LoadSpec[]} loads
     * @param {number[]} extra
     */
    const loaded = (what, length, supports, loads, extra) =>
      call("loaded_beam_supports", what, [
        codeOf(SUPPORTS, supports, "supports"),
        length,
        loads.length,
        ...Array.from(loads, loadValues).flat(),
        ...extra,
      ]);

    /**
     * @param {string} name
     * @param {number[]} args
     */
    const value = (name, args) => call(name, "value", args);
    // Keep the existing iterable requirement of spreads; the public types stay ArrayLike.
    /**
     * @param {ArrayLike<number>} axles
     * @param {ArrayLike<number>} spacings
     */
    const train = (axles, spacings) => [
      axles.length,
      spacings.length,
      .../** @type {ArrayLike<number> & Iterable<number>} */ (axles),
      .../** @type {ArrayLike<number> & Iterable<number>} */ (spacings),
    ];
    /** @param {import("./beams.js").SpanLoad[]} spans */
    const spanValues = (spans) => [
      spans.length,
      ...Array.from(spans, ({ length, w, p, a }) => [length, w, p, a]).flat(),
    ];

    /**
     * The plain (number only) form of each method; `overload` widens it below.
     * @type {Omit<import("./beams.js").Functions, keyof import("./beams.js").NumberForms | "reactions" | "at" | "extremes" | "influenceReactionA" | "influenceReactionB" | "influenceShear" | "influenceMoment" | "influenceDeflection" | "influenceSlope"> & {
     *   reactions(kind: string, args: ArrayLike<number>): import("./beams.js").Reactions;
     *   at(kind: string, args: ArrayLike<number>, x: number, e: number, i: number): import("./beams.js").Response;
     *   extremes(kind: string, args: ArrayLike<number>, e: number, i: number): import("./beams.js").Extremes;
     *   influenceReactionA(span: number, loadX: number): number;
     *   influenceReactionB(span: number, loadX: number): number;
     *   influenceShear(span: number, section: number, loadX: number): number;
     *   influenceMoment(span: number, section: number, loadX: number): number;
     *   influenceDeflection(span: number, section: number, loadX: number, e: number, i: number): number;
     *   influenceSlope(span: number, section: number, loadX: number, e: number, i: number): number;
     * }}
     */
    const plainApi = {
      call,
      reactions: (kind, args) => reactionsOf(kindCall(kind, "reactions", args)),
      at: (kind, args, x, e, i) =>
        responseOf(kindCall(kind, "at", [
          .../** @type {ArrayLike<number> & Iterable<number>} */ (args), x, e, i,
        ])),
      extremes: (kind, args, e, i) =>
        extremesOf(kindCall(kind, "extremes", [
          .../** @type {ArrayLike<number> & Iterable<number>} */ (args), e, i,
        ])),
      loadedReactions: (length, supports, loads) =>
        reactionsOf(loaded("reactions", length, supports, loads, [])),
      loadedAt: (length, supports, loads, x, e, i) =>
        responseOf(loaded("at", length, supports, loads, [x, e, i])),
      loadedExtremes: (length, supports, loads, e, i) =>
        extremesOf(loaded("extremes", length, supports, loads, [e, i])),
      influenceReactionA: (span, loadX) => value("influence_reaction_a", [span, loadX])[0],
      influenceReactionB: (span, loadX) => value("influence_reaction_b", [span, loadX])[0],
      influenceShear: (span, section, loadX) =>
        value("influence_shear", [span, section, loadX])[0],
      influenceMoment: (span, section, loadX) =>
        value("influence_moment", [span, section, loadX])[0],
      influenceDeflection: (span, section, loadX, e, i) =>
        value("influence_deflection", [span, section, loadX, e, i])[0],
      influenceSlope: (span, section, loadX, e, i) =>
        value("influence_slope", [span, section, loadX, e, i])[0],
      searchExtremes: (kind, args, e, i, couples) =>
        extremesOf(
          value("search_extremes", [
            codeOf(kinds, kind, "beam kind"),
            .../** @type {ArrayLike<number> & Iterable<number>} */ (args),
            e,
            i,
            couples.length,
            .../** @type {ArrayLike<number> & Iterable<number>} */ (couples),
          ]),
        ),
      beamCheck: (input) => {
        const { length, support, load, e, i, extremeFibre } = input;
        if (load === null || typeof load !== "object") throw badCall("unknown load");
        const uniform = "w" in load;
        const code = 2 * codeOf(CHECK_SUPPORTS, support, "check support") + (uniform ? 1 : 0);
        const values = value("beam_check", [
          length,
          code,
          uniform ? 0 : /** @type {{a: number}} */ (load).a,
          uniform ? /** @type {{w: number}} */ (load).w : /** @type {{p: number}} */ (load).p,
          e,
          i,
          extremeFibre,
        ]);
        const [forceA, forceB, momentA, momentB, largestShear, moment, momentX, deflection, deflectionX, stress, ratio] = values;
        return {
          forceA,
          forceB,
          momentA,
          momentB,
          largestShear,
          moment: { value: moment, x: momentX },
          deflection: { value: deflection, x: deflectionX },
          stress,
          spanRatio: Number.isNaN(ratio) ? null : ratio,
        };
      },
      movingMaxMomentAt: (span, section, axles, spacings) =>
        movingOf(value("moving_max_moment_at", [span, section, ...train(axles, spacings)])),
      movingMaxMoment: (span, axles, spacings) =>
        movingOf(value("moving_max_moment", [span, ...train(axles, spacings)])),
      continuousSpanEnds: (spans) => {
        const ends = value("continuous_span_ends", spanValues(spans));
        return Array.from({ length: ends.length / 4 }, (_, k) => {
          const [momentLeft, momentRight, shearLeft, shearRight] = ends.subarray(4 * k, 4 * k + 4);
          return { momentLeft, momentRight, shearLeft, shearRight };
        });
      },
      continuousExtremes: (spans, e, i) => {
        const all = value("continuous_extremes", [...spanValues(spans), e, i]);
        return Array.from({ length: all.length / 4 }, (_, k) => extremesOf(all.subarray(4 * k, 4 * k + 4)));
      },
      continuousAt: (spans, span, x, e, i) =>
        responseOf(value("continuous_at", [...spanValues(spans), span, x, e, i])),
    };
    const api = /** @type {import("./beams.js").Functions} */ (/** @type {unknown} */ (plainApi));
    for (const [method, name] of [["influenceReactionA", "influence_reaction_a"], ["influenceReactionB", "influence_reaction_b"], ["influenceShear", "influence_shear"], ["influenceMoment", "influence_moment"], ["influenceDeflection", "influence_deflection"], ["influenceSlope", "influence_slope"]]) {
      const key = /** @type {"influenceReactionA"} */ (method);
      api[key] = overload(api[key], args => uncertain(name, 4, /** @type {import("./beams.js").Measured[]} */ (args), ["value"]), args => args.every(x => typeof x === "number"));
    }
    for (const [method, operation, fields] of /** @type {["reactions" | "at" | "extremes", number, string[]][]} */ ([["reactions", 1, ["forceA", "forceB", "momentA", "momentB"]], ["at", 2, ["shear", "moment", "slope", "deflection"]], ["extremes", 3, ["momentValue", "momentX", "deflectionValue", "deflectionX"]]])) {
      const plain = api[method];
      const wrapped = overload(plain, args => uncertain(/** @type {string} */ (args[0]), operation, [...Array.from(/** @type {import("./beams.js").Measured[]} */ (args[1])), .../** @type {import("./beams.js").Measured[]} */ (args.slice(2))], fields), args => Array.from(/** @type {number[]} */ (args[1])).every(x => typeof x === "number") && args.slice(2).every(x => typeof x === "number"));
      Object.assign(api, {[method]: wrapped});
    }
    return api;
  };

  const f64 = precision("rm_beams_wasm_call");
  const f32 = precision("rm_beams_wasm_call_f32");
// @generated number forms: tools/gen_wasm_number_forms.py
  for (const api of [f64, f32]) Object.assign(api, {
    influenceReactionAF32: (/** @type {unknown[]} */ ...args) => numberForm(f32.influenceReactionA, args, "single"),
    influenceReactionARatio: (/** @type {unknown[]} */ ...args) => numberForm(f64.influenceReactionA, args, "ratio"),
    influenceReactionAI64: (/** @type {unknown[]} */ ...args) => numberForm(f64.influenceReactionA, args, "integer"),
    influenceReactionBF32: (/** @type {unknown[]} */ ...args) => numberForm(f32.influenceReactionB, args, "single"),
    influenceReactionBRatio: (/** @type {unknown[]} */ ...args) => numberForm(f64.influenceReactionB, args, "ratio"),
    influenceReactionBI64: (/** @type {unknown[]} */ ...args) => numberForm(f64.influenceReactionB, args, "integer"),
    influenceShearF32: (/** @type {unknown[]} */ ...args) => numberForm(f32.influenceShear, args, "single"),
    influenceShearRatio: (/** @type {unknown[]} */ ...args) => numberForm(f64.influenceShear, args, "ratio"),
    influenceShearI64: (/** @type {unknown[]} */ ...args) => numberForm(f64.influenceShear, args, "integer"),
    influenceMomentF32: (/** @type {unknown[]} */ ...args) => numberForm(f32.influenceMoment, args, "single"),
    influenceMomentRatio: (/** @type {unknown[]} */ ...args) => numberForm(f64.influenceMoment, args, "ratio"),
    influenceMomentI64: (/** @type {unknown[]} */ ...args) => numberForm(f64.influenceMoment, args, "integer"),
    influenceDeflectionF32: (/** @type {unknown[]} */ ...args) => numberForm(f32.influenceDeflection, args, "single"),
    influenceDeflectionRatio: (/** @type {unknown[]} */ ...args) => numberForm(f64.influenceDeflection, args, "ratio"),
    influenceDeflectionI64: (/** @type {unknown[]} */ ...args) => numberForm(f64.influenceDeflection, args, "integer"),
    influenceSlopeF32: (/** @type {unknown[]} */ ...args) => numberForm(f32.influenceSlope, args, "single"),
    influenceSlopeRatio: (/** @type {unknown[]} */ ...args) => numberForm(f64.influenceSlope, args, "ratio"),
    influenceSlopeI64: (/** @type {unknown[]} */ ...args) => numberForm(f64.influenceSlope, args, "integer"),
    movingMaxMomentAtF32: (/** @type {unknown[]} */ ...args) => numberForm(f32.movingMaxMomentAt, args, "single"),
    movingMaxMomentAtRatio: (/** @type {unknown[]} */ ...args) => numberForm(f64.movingMaxMomentAt, args, "ratio"),
    movingMaxMomentAtI64: (/** @type {unknown[]} */ ...args) => numberForm(f64.movingMaxMomentAt, args, "integer"),
    movingMaxMomentF32: (/** @type {unknown[]} */ ...args) => numberForm(f32.movingMaxMoment, args, "single"),
    movingMaxMomentRatio: (/** @type {unknown[]} */ ...args) => numberForm(f64.movingMaxMoment, args, "ratio"),
    movingMaxMomentI64: (/** @type {unknown[]} */ ...args) => numberForm(f64.movingMaxMoment, args, "integer"),
    beamCheckF32: (/** @type {unknown[]} */ ...args) => numberForm(f32.beamCheck, args, "single"),
    beamCheckRatio: (/** @type {unknown[]} */ ...args) => numberForm(f64.beamCheck, args, "ratio"),
    beamCheckI64: (/** @type {unknown[]} */ ...args) => numberForm(f64.beamCheck, args, "integer"),
  });
// end generated number forms
  return {
    version,
    exports: wasm,
    functionNames,
    kinds,
    f64,
    f32,
    stiffness: { f64: stiffness(f64.call), f32: stiffness(f32.call) },
  };
}
