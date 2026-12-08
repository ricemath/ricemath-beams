# @ricemath/beams

JavaScript wrapper of the ricemath-beams WebAssembly module: reactions, shear, moment, slope and deflection
of beams. The wrapper computes nothing; every number comes from the packaged `beams.wasm`.

## Install

```sh
npm install @ricemath/beams
```

Node 22 or later. In a browser, `load()` fetches `beams.wasm` next to `beams.js`.

## Example (Node)

```js
import { load } from "@ricemath/beams";

// With no argument, load() reads the beams.wasm file of the package.
const beams = await load();

// Simple span of 6 with a uniform load of 10.
const r = beams.f64.reactions("simple_uniform", [6, 10]);
console.log(r.forceA, r.forceB); // 30 30
console.log(beams.version);
```

`load(bytes)` still accepts the `.wasm` bytes or a compiled `WebAssembly.Module`.

## Documentation

All functions, units, sign rules and errors:
[docs/wasm.md](https://github.com/ricemath/ricemath-beams-rust/blob/HEAD/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option. See `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
