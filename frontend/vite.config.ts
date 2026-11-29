import { defineConfig } from "vite";

// base relativa: la página funciona tanto en local como en GitHub Pages.
export default defineConfig({
  base: "./",
  define: { global: "globalThis" },
});
