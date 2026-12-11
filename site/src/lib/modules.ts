// The modules and the counts on the home page (plan 6.35), bundled at build time from the
// worked examples the PC app's tests keep true (tests/vectors/, pc/app/tests/counts.rs).
// Counts of what the app has, never speed or other measurements.
import modulesJson from "../../../tests/vectors/modules.json";
import countsJson from "../../../tests/vectors/counts.json";

export interface Module {
  id: string;
  name: string;
  line: string;
  adds: string[];
  alwaysOn: boolean;
}

export const modules: Module[] = modulesJson;
export const counts: { modules: number; actions: number; icons: number; templates: number } = countsJson;
