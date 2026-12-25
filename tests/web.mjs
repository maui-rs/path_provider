import { test } from "node:test";
import assert from "node:assert/strict";
import { invoke } from "../platforms/web/index.js";
const get = async (kind) => JSON.parse(await invoke(JSON.stringify({kind})));

test("a missing downloads path does not depend on OPFS availability", async () => {
  assert.deepEqual(await get("downloads"), []);
  await assert.rejects(get("external"), /No browser filesystem/);
});
test("each application directory is created under the origin root", async () => {
  const calls = [];
  const storage = {getDirectory: async () => ({
    getDirectoryHandle: async (name, options) => calls.push([name, options.create])
  })};
  Object.defineProperty(globalThis,"navigator",{value:{storage}});
  for (const name of ["temporary","cache","documents","support"]) {
    assert.deepEqual(await get(name),["opfs:/"+name]);
    assert.deepEqual(calls.pop(),[name,true]);
  }
});
