// The network guard works: a check that reached for the internet would fail.
import assert from "node:assert/strict";
import net from "node:net";
import { test } from "node:test";

test("only this computer can be reached", () => {
  assert.throws(() => net.connect({ host: "example.com", port: 443 }), /this computer only/);
  const local = net.connect({ host: "127.0.0.1", port: 9 });
  local.on("error", () => {}); // nothing listens there; reaching for it is what's allowed
  local.destroy();
});
