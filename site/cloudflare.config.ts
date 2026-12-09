import { bindings, defineConfig } from "cf/config";

export default defineConfig({
  worker: {
    name: "orckales-site",
    compatibilityDate: "2026-12-01",
    entrypoint: "src/index.ts",
    domains: ["orckales.wgw.lol"],
    workersDev: false,
    // A pull request deploys a preview, which needs a preview URL.
    previewUrls: true,
    assets: {
      // Blume links pages without a trailing slash.
      htmlHandling: "drop-trailing-slash",
      notFoundHandling: "404-page",
      runWorkerFirst: true,
    },
    env: { ASSETS: bindings.assets() },
  },
});
