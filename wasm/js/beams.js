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

// The index of a name in these lists is its code in the module.
const WHATS = ["new", "reactions", "at", "extremes", "value"];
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
  // The general stiffness method for one precision, over its `call`. The names mirror the Rust
  // module `stiffness`, which is not re-exported at the root.
  /**
   * @param {import("./beams.js").Functions["call"]} call
   * @returns {import("./beams.js").StiffnessFunctions}
   */
  const stiffness = (call) => {
    /**
     * @param {string} name
     * @param {number[]} args
     */
    const value = (name, args) => call(name, "value", args);
    /**
     * @param {import("./beams.js").StiffnessSpan[]} spans
     * @param {import("./beams.js").NodeSupport[]} supports
     */
    const stiffnessValues = (spans, supports) => [
      spans.length,
      ...Array.from(spans, ({ length, e, i, loads }) => [
        length,
        e,
        i,
        loads.length,
        ...Array.from(loads, loadValues).flat(),
      ]).flat(),
      supports.length,
      ...Array.from(supports, (node) => codeOf(NODES, node, "node support")),
    ];
    return {
      stiffnessSolve: (spans, supports) => {
        const all = value("stiffness_solve", stiffnessValues(spans, supports));
        return Array.from({ length: all.length / 8 }, (_, k) => {
          const [forceA, forceB, momentA, momentB, deflectionA, slopeA, deflectionB, slopeB] =
            all.subarray(8 * k, 8 * k + 8);
          return {
            ends: { forceA, forceB, momentA, momentB },
            deflectionA,
            slopeA,
            deflectionB,
            slopeB,
          };
        });
      },
      stiffnessAt: (spans, supports, span, x) => {
        const [shear, moment, slope, deflection] = value("stiffness_at", [
          ...stiffnessValues(spans, supports),
          span,
          x,
        ]);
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

    return {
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
  };

  const f64 = precision("rm_beams_wasm_call");
  const f32 = precision("rm_beams_wasm_call_f32");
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
