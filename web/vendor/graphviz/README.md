# Vendored GraphViz

`graphviz.js` is `dist/index.js` from the npm package
[@hpcc-js/wasm-graphviz](https://www.npmjs.com/package/@hpcc-js/wasm-graphviz)
1.32.1 (GraphViz compiled to WebAssembly, inlined in one ES module), copied
so the page needs no CDN. The only change is the last line, a
`sourceMappingURL` comment, removed because the map isn't copied. Apache-2.0; see `LICENSE` and
`THIRD-PARTY-NOTICES.txt`.

SHA-256 of the package's file: 8ad8ee12a2e568153e49a030469f157f9a5f88cf56ee29be3fe6ae246bd523fc
SHA-256 of graphviz.js here:   ad85f4f76254b09607b9f2356fd2e4704105abe5f2d9790e9f9084386fc9be80

To update: `npm pack @hpcc-js/wasm-graphviz@VERSION`, unpack it, copy
`package/dist/index.js` here as `graphviz.js` along with `LICENSE` and
`THIRD-PARTY-NOTICES.txt`, delete its `sourceMappingURL` line, and update the version and hash above.
