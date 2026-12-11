// Privacy rule, enforced: the checks may talk to this computer only, never the internet.
// Loaded before every test file (`npm test`); any other host fails the test at once.
import net from "node:net";

const LOCAL = new Set(["localhost", "127.0.0.1", "::1"]);
const connect = net.Socket.prototype.connect;

net.Socket.prototype.connect = function guarded(...args) {
  const first = args[0];
  const options = Array.isArray(first) ? first[0] : first;
  const host =
    typeof options === "object" && options !== null
      ? (options.host ?? "localhost")
      : typeof args[1] === "string"
        ? args[1]
        : "localhost";
  const pipe = typeof options === "object" && options !== null && options.path;
  if (!pipe && !LOCAL.has(host)) {
    throw new Error(`The checks may talk to this computer only, not ${host}`);
  }
  return connect.apply(this, args);
};
