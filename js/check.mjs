import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = dirname(fileURLToPath(import.meta.url));
const pkg = JSON.parse(readFileSync(join(root, "package.json"), "utf8"));
const types = readFileSync(join(root, "index.d.ts"), "utf8");
const source = readFileSync(join(root, "index.js"), "utf8");

const fail = (message) => {
  console.error(message);
  process.exit(1);
};

if (pkg.name !== "kdspeak") fail("package name must be kdspeak");
if (pkg.types !== "./index.d.ts") fail("package types must point at index.d.ts");
if (pkg.main !== "./index.js") fail("package main must point at index.js");
if (!types.includes("synthesize(text: string, options?: SpeakOptions): Promise<Float32Array>")) {
  fail("worker client types must declare synthesize");
}
if (!source.includes("synthesize(text, options = {})")) {
  fail("worker client must implement synthesize");
}
if (!source.includes("client.speak(text, options)")) {
  fail("synthesize must be built on the streaming speak method");
}
if (!types.includes("pitch: number")) {
  fail("engine types must declare pitch");
}
if (!types.includes("spellUnknown: boolean")) {
  fail("engine types must declare spellUnknown");
}
if (!types.includes('subtitles(text: string, format: "srt" | "vtt"): string')) {
  fail("engine types must declare subtitles");
}
console.log("js package checks passed");
