// The phone's messages to its PC (plan 5.23): tests/vectors/messages.json holds one of
// each. The phone's own tests build each from its type (ToPcTest); here each type must be
// one the PC's code handles, so neither app can send or expect a type the other doesn't know.
import assert from "node:assert/strict";
import { test } from "node:test";
import { read } from "./lib.mjs";

const vectors = JSON.parse(read("tests", "vectors", "messages.json"));
const pcCode = [
  read("pc", "core", "src", "hub.rs"),
  read("pc", "link", "src", "glue.rs"),
  read("pc", "app", "src", "engine.rs"),
].join("\n");

test("each message the phone sends has its type, and no type is listed twice", () => {
  const types = vectors.toPc.map((message) => message.type);
  assert.ok(types.length > 20, "the phone's messages are there");
  assert.deepEqual(types.filter((type, at) => types.indexOf(type) !== at), []);
  for (const message of vectors.toPc) assert.equal(typeof message.type, "string");
});

test("the PC's code handles each type the phone sends", () => {
  const unknown = vectors.toPc.map((message) => message.type).filter((type) => !pcCode.includes(`"${type}"`));
  assert.deepEqual(unknown, [], "the PC has no handler for these");
});
