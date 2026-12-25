import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";

test("comment guard compiles with actions/github-script@v7 bindings", () => {
  const workflow = new URL("../.github/workflows/comment-guard.yml", import.meta.url);
  const script = readFileSync(workflow, "utf8").split("script: |")[1];
  assert.ok(script?.trim(), "missing comment guard script");

  const AsyncFunction = Object.getPrototypeOf(async function () {}).constructor;
  new AsyncFunction("github", "context", "core", "exec", "glob", "io", "require", script);
});
