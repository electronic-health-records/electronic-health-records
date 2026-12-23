import adapter from "@sveltejs/adapter-auto";
import { vitePreprocess } from "@sveltejs/vite-plugin-svelte";
import { sveltekit } from "@sveltejs/kit/vite";
import { svelteTesting } from "@testing-library/svelte/vite";
import { defineConfig } from "vitest/config";
import { contentSecurityPolicy } from "./src/lib/security-headers.ts";

export default defineConfig({
    // `svelteTesting()` selects Svelte's browser/client resolve condition so
    // components mount client-side under jsdom (rather than SSR), and wires
    // testing-library auto-cleanup. It only affects the vitest run.
    plugins: [
        sveltekit({
            preprocess: vitePreprocess(),
            adapter: adapter(),
            csp: contentSecurityPolicy(),
            alias: { $lib: "src/lib" }
        }),
        svelteTesting()
    ],
    server: { port: 5173, strictPort: false },
    test: {
        include: ["tests/unit/**/*.{test,spec}.{ts,js}"],
        environment: "jsdom",
        globals: true,
        coverage: {
            provider: "v8",
            include: ["src/**/*.ts", "src/**/*.svelte"],
            exclude: ["src/**/*.d.ts"],
            reporter: ["text"],
            // Just under what was measured on 2026-12-23 (AD-43). A floor may rise; lowering one needs a written reason.
            thresholds: {
                "src/**/*.ts": { lines: 90, branches: 83 },
                "src/**/*.svelte": { lines: 90, branches: 64 },
            },
        },
    },
});
