// Every key action, for the home page's wall of keys and its numbers, bundled at build time
// from tests/vectors/actions.json and icons.json, which pc/app/tests/counts.rs keeps true
// to the PC app's own lists. So no number on the page can go out of date.
import actionsJson from "../../../tests/vectors/actions.json";
import iconsJson from "../../../tests/vectors/icons.json";

interface Action { name: string; pack: string; icon: string; needsObs: boolean }
export const actions: Action[] = actionsJson;
export const icons: Record<string, string> = iconsJson;

/** The apps and services with keys, a chat or lights of their own (tests/site-apps.test.mjs
 *  looks for each one in the app's code). Grouped as the home page lists them. */
export const APPS = {
  editing: ["Premiere Pro", "DaVinci Resolve", "CapCut", "Photoshop", "Vegas Pro", "Filmora", "Audacity"],
  work: ["Slack", "PowerPoint", "Google Slides", "VS Code", "Cursor"],
  streaming: ["OBS Studio", "Streamlabs", "VoiceMeeter", "vMix"],
  calls: ["Teams", "Zoom", "Google Meet", "Discord"],
  lights: ["Philips Hue", "Elgato", "Home Assistant"],
  chat: ["Twitch", "YouTube", "Kick"],
};

const list = (names: string[], shown = names.length) => {
  const first = names.slice(0, shown);
  const more = names.length - first.length;
  return more ? `${first.join(", ")} and ${more} more` : `${first.slice(0, -1).join(", ")} and ${first.at(-1)}`;
};

const GROUPS: [name: string, line: string, packs: string[]][] = [
  ["Editing", list(APPS.editing, 3), ["editing"]],
  ["Work and your PC", "Windows, YouTube, slides, VS Code and sounds", ["laptop", "work", "present", "browser", "coding"]],
  ["Streaming", list(APPS.streaming), ["obs", "vertical", "streamlabs", "voicemeeter", "vmix"]],
  ["Calls", list(APPS.calls), ["meetings", "gaming"]],
  ["Lights", list(APPS.lights), ["hue", "elgato", "homeassistant"]],
  ["Timers and steps", "Countdowns, counters and keys that do several things", ["clocks", "steps"]],
];

export interface Group { name: string; line: string; keys: [name: string, icon: string][] }
export const groups: Group[] = GROUPS.map(([name, line, packs]) => ({
  name,
  line,
  keys: actions.filter((action) => packs.includes(action.pack)).map((action) => [action.name, action.icon]),
}));
const grouped = groups.reduce((sum, group) => sum + group.keys.length, 0);
if (grouped !== actions.length) throw new Error(`${actions.length - grouped} actions are in no group: add their pack in src/lib/actions.ts`);

const inPacks = (...packs: string[]) => actions.filter((action) => packs.includes(action.pack)).length;
export const numbers = {
  actions: actions.length,
  withoutObs: actions.filter((action) => !action.needsObs).length,
  /** To the nearest whole number */
  withoutObsPercent: Math.round((100 * actions.filter((action) => !action.needsObs).length) / actions.length),
  apps: Object.values(APPS).flat().length,
  work: inPacks("laptop", "work", "present", "editing"),
  obs: actions.filter((action) => action.needsObs).length,
};
