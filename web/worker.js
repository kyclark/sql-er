// Runs sql-er (Rust, as WebAssembly) and GraphViz off the page's main thread,
// so a large schema doesn't freeze typing while it is laid out.
//
// In:  {id, sql, options, engine}
// Out: {id, result} where result is sql-er's output (see src/wasm.rs) plus
//      svg (string) or svgError (string), or {id, fatal} if loading failed.

import init, { diagram } from "./pkg/sql_er.js";
import { Graphviz } from "./vendor/graphviz/graphviz.js";

const ready = Promise.all([init(), Graphviz.load()]).then(([, gv]) => gv);

self.onmessage = async ({ data: { id, sql, options, engine } }) => {
  let graphviz;
  try {
    graphviz = await ready;
  } catch (e) {
    self.postMessage({ id, fatal: String(e) });
    return;
  }
  const result = JSON.parse(diagram(sql, JSON.stringify(options)));
  if (!result.error) {
    try {
      result.svg = graphviz.layout(result.dot, "svg", engine);
    } catch (e) {
      result.svgError = String(e?.message ?? e);
    }
  }
  self.postMessage({ id, result });
};
