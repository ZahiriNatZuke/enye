// Settings window logic: plain DOM, no framework. Every change is saved at once.
"use strict";

const invoke = window.__TAURI__.core.invoke;
const ICONS = {
  general: "\uE713", activation: "\uE765", characters: "\uE8D2", bar: "\uE90E", games: "\uE7FC", about: "\uE946",
  warning: "\uE7BA", error: "\uEA39", remove: "\uE74D", close: "\uE711", up: "\uE70E", down: "\uE70D", info: "\uE946",
};
const PAGES = ["general", "activation", "characters", "bar", "games", "about"];
const TITLES = { general: "navGeneral", activation: "navActivation", characters: "navCharacters", bar: "navBar", games: "navGames", about: "navAbout" };
const POSITIONS = [
  ["top-left", "tl"], ["top-center", "tc"], ["top-right", "tr"],
  ["left", "ml"], ["center", "mc"], ["right", "mr"],
  ["bottom-left", "bl"], ["bottom-center", "bc"], ["bottom-right", "br"],
];
// The same limits the program applies when it saves (crates/core/src/config.rs).
const MAX_CUSTOM_CHARS = 8;
const MAX_CUSTOM_PER_KEY = 24;
const CONTROLS = "button, input";
// The signs the gesture keys carry on a US keyboard, which is how the configuration names them.
const US_SIGNS = { comma: ",", period: ".", minus: "-", plus: "=", slash: "/", backslash: "\\", semicolon: ";", quote: "'" };
const LISTS = ["excludedApps", "allowedApps", "gameFolders"];
const narrow = matchMedia("(max-width: 760px)");
const sleep = ms => new Promise(resolve => setTimeout(resolve, ms));

let state = null;
let page = "general";
let saving = false;
let unsaved = false;
let descriptions = 0;
/** The drop-down list that is open, if any. */
let openList = null;
let renderWhenListCloses = false;
/** Things that live only while the window is open: open lists, messages, what to focus next. */
let transient = {
  update: {}, picker: null, importMessage: "", importConfirm: false, customKey: "a", error: "", notes: {}, undo: null, starting: false, focus: null, text: null,
  drafts: {}, saveFailed: "", unapplied: false, added: null, holdBefore: "space",
};

function lang() {
  const choice = state.config.language;
  return choice === "auto" ? (state.systemSpanish ? "es" : "en") : choice;
}
function t(key) { return TEXTS[lang()][key]; }

/** Small element builder: el("div", { class: "x", onclick }, child, "text"). */
function el(tag, props, ...children) {
  const node = document.createElement(tag);
  for (const [name, value] of Object.entries(props || {})) {
    if (value === false || value == null) continue;
    if (name.startsWith("on")) node.addEventListener(name.slice(2), value);
    else if (name === "class") node.className = value;
    else if (name in node && name !== "list") node[name] = value;
    else node.setAttribute(name, value === true ? "" : value);
  }
  for (const child of children.flat(Infinity)) {
    if (child != null && child !== false) node.append(child);
  }
  return node;
}
const icon = name => el("span", { class: "icon", "aria-hidden": "true" }, ICONS[name]);

/** Says something to a screen reader without moving the focus. */
function announce(text) {
  document.getElementById("live").textContent = text;
}

function luminance(rgb) {
  const [r, g, b] = rgb.map(v => (v / 255 <= 0.03928 ? v / 255 / 12.92 : ((v / 255 + 0.055) / 1.055) ** 2.4));
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

function applyTheme() {
  const choice = state.config.theme;
  const dark = choice === "dark" || (choice === "auto" && matchMedia("(prefers-color-scheme: dark)").matches);
  const root = document.documentElement;
  root.dataset.theme = dark ? "dark" : "light";
  root.lang = lang();
  root.classList.toggle("solid", !state.mica);
  let accent = [1, 3, 5].map(i => parseInt(state.accent.slice(i, i + 2), 16));
  // On dark surfaces Windows fills its controls with a lighter shade of the accent.
  if (dark) accent = accent.map(v => Math.round(v + (255 - v) * 0.45));
  const light = luminance(accent);
  root.style.setProperty("--accent", `rgb(${accent.join(" ")})`);
  // White, as Windows itself draws on its accent, unless the accent is too bright for white to be read on it.
  // The line is 4:1 and not 4.5:1 because the default blue of Windows 10 sits at 4.497:1.
  const [onWhite, onBlack] = [1.05 / (light + 0.05), (light + 0.05) / 0.05];
  root.style.setProperty("--on-accent", onWhite >= 4 || onWhite >= onBlack ? "#fff" : "#000");
}

/** Shows a problem at the top of the page, in plain words, with the system's own detail after it. */
function fail(key, detail) {
  transient.error = t(key) + (detail ? ` (${detail})` : "");
  render();
}

/** An action worked: what the previous attempt complained about no longer applies. */
function solved() {
  transient.error = "";
}

const agentUp = () => state.agent.state !== "stopped";

/** Saves at once. A change made while a save is on its way is saved right after it, never dropped. */
async function save() {
  if (state.configUnreadable) return;
  if (saving) {
    unsaved = true;
    return;
  }
  saving = true;
  const sent = JSON.stringify(state.config);
  let redraw = false;
  try {
    const saved = await invoke("save_config", { config: state.config, stamp: state.stamp });
    state.stamp = saved.stamp;
    if (JSON.stringify(state.config) === sent && JSON.stringify(saved.config) !== sent) {
      // The program cleaned something up (a quoted path, a value out of range): show what was kept.
      state.config = saved.config;
      redraw = true;
    }
    const added = transient.added;
    transient.added = null;
    if (added && saved.config[added.key].length <= added.before) {
      tell(added.key, t("notAdded")(added.value));
      redraw = true;
    }
    if (transient.saveFailed || transient.unapplied !== !saved.applied) redraw = true;
    transient.saveFailed = "";
    transient.unapplied = !saved.applied;
  } catch (error) {
    if (error === "changed") {
      saving = false;
      unsaved = false;
      return reloadConfig("changedElsewhere");
    }
    if (error === "unreadable") state.configUnreadable = true;
    else transient.saveFailed = String(error);
    redraw = true;
  }
  saving = false;
  if (unsaved && !transient.saveFailed && !state.configUnreadable) {
    unsaved = false;
    return save();
  }
  if (redraw) render();
}

/** Reads everything again from disk: after another program changed the file, or to try again. */
async function reloadConfig(noteKey) {
  try {
    state = await invoke("load_state");
    Object.assign(transient, { undo: null, notes: {}, saveFailed: "", error: noteKey ? t(noteKey) : "" });
    invoke("set_window_theme", { theme: state.config.theme });
  } catch (error) {
    transient.error = `${t("actionError")} (${error})`;
  }
  render();
}

/** `undo` ({ key, text }) offers to take this change back, next to the list it came from. */
function change(patch, rerender = true, undo = null) {
  const before = undo && JSON.stringify(state.config);
  Object.assign(state.config, patch);
  // A remark about the previous attempt no longer applies once something else changes.
  transient.notes = {};
  transient.importMessage = "";
  transient.undo = undo && { ...undo, config: before };
  if (undo) announce(undo.text);
  save();
  if ("theme" in patch) {
    invoke("set_window_theme", { theme: state.config.theme });
  }
  if (rerender) render();
}

// ---- Building blocks -------------------------------------------------------

/** Greys a block out and takes its controls out of reach of the mouse and the keyboard. */
function disable(node) {
  node.classList.add("disabled");
  for (const control of node.querySelectorAll(CONTROLS)) control.disabled = true;
  return node;
}

function card(title, desc, control, options = {}) {
  const id = desc ? `desc-${++descriptions}` : null;
  const node = el("div", { class: "card" + (options.sub ? " sub" : "") },
    options.icon && icon(options.icon),
    el("div", { class: "card-text" }, el("div", { class: "card-title" }, title), desc && el("div", { class: "card-desc", id }, desc)),
    el("div", { class: "card-control" }, control));
  if (id) node.querySelector(".card-control :is(input, .select)")?.setAttribute("aria-describedby", id);
  return options.disabled ? disable(node) : node;
}

function toggle(checked, onchange, label, fid) {
  return [
    el("span", { class: "value-label switch-label", "aria-hidden": "true" }, checked ? t("on") : t("off")),
    el("label", { class: "switch" },
      el("input", { type: "checkbox", role: "switch", checked, "aria-label": label, "data-fid": fid, onchange: e => onchange(e.target.checked) }),
      el("span")),
  ];
}

function toggleCard(key, title, desc, options) {
  return card(t(title), desc, toggle(state.config[key], v => change({ [key]: v }), t(title), "tg-" + key), options);
}

// ---- Drop-down list ----------------------------------------------------------
// The system's own list opens outside the page and cannot be styled, so this one is drawn here: a
// button that shows the value and a list over the page. The keyboard stays on the button.

function select(value, choices, onchange, label, fid) {
  const current = choices.find(([id]) => id === value) || choices[0];
  const button = el("button", {
    class: "select", type: "button", role: "combobox", "aria-haspopup": "listbox", "aria-expanded": "false", "aria-label": label, "data-fid": fid,
    onclick: () => (openList?.fid === fid ? closeList() : showList(button, choices, value, onchange, label)),
    onkeydown: e => listKey(e, button, choices, value, onchange, label),
  }, el("span", { class: "select-text" }, current[1]));
  return button;
}

function showList(button, choices, value, onpick, label) {
  closeList();
  const fid = button.dataset.fid;
  const id = "list-" + fid;
  const layer = el("div", { class: "listbox", role: "listbox", id, "aria-label": label },
    choices.map(([choice, text], index) => el("div", {
      class: "option", role: "option", id: `${id}-${index}`, "aria-selected": String(choice === value),
      onclick: () => pickOption(index), onmousemove: () => setActive(index, false),
    }, text)));
  document.body.append(layer);
  // Below the button; above it when there is no room; never taller than the window.
  const box = button.getBoundingClientRect();
  const room = innerHeight - 16;
  layer.style.maxHeight = Math.min(324, room) + "px";
  layer.style.minWidth = box.width + "px";
  const height = layer.offsetHeight;
  const below = box.bottom + 2;
  const top = below + height <= innerHeight - 8 ? below : Math.max(8, box.top - 2 - height);
  layer.style.top = top + "px";
  layer.style.left = Math.max(8, Math.min(box.left, innerWidth - 8 - layer.offsetWidth)) + "px";
  button.setAttribute("aria-expanded", "true");
  button.setAttribute("aria-controls", id);
  // Where the page was when the list opened: giving the button the focus can scroll it into view, and that
  // scroll is only announced afterwards. It must not close the list that was just opened.
  const scrolled = document.getElementById("page").scrollTop;
  openList = { fid, button, layer, choices, value, onpick, scrolled, active: -1, typed: "", typedAt: 0 };
  setActive(Math.max(0, choices.findIndex(([choice]) => choice === value)), true);
  // Opening shows the chosen one; the ring waits for the first key that moves.
  openList.layer.classList.remove("keys");
}

function setActive(index, scroll) {
  const list = openList;
  if (!list) return;
  // The ring is for the keyboard; the mouse has its pointer to say where it is.
  list.layer.classList.toggle("keys", scroll);
  if (index === list.active) return;
  list.layer.children[list.active]?.classList.remove("active");
  list.active = index;
  const option = list.layer.children[index];
  option.classList.add("active");
  list.button.setAttribute("aria-activedescendant", option.id);
  if (scroll) option.scrollIntoView({ block: "nearest" });
}

function closeList() {
  const list = openList;
  if (!list) return;
  openList = null;
  list.layer.remove();
  for (const name of ["aria-controls", "aria-activedescendant"]) list.button.removeAttribute(name);
  list.button.setAttribute("aria-expanded", "false");
  if (renderWhenListCloses) {
    renderWhenListCloses = false;
    render();
  }
}

function pickOption(index) {
  const { choices, value, onpick, fid } = openList;
  closeList();
  transient.focus = fid;
  if (choices[index][0] !== value) onpick(choices[index][0]);
  else restoreFocus(null);
}

function listKey(event, button, choices, value, onpick, label) {
  const { key } = event;
  const typing = key.length === 1 && key !== " " && !event.ctrlKey && !event.altKey && !event.metaKey;
  if (!openList) {
    if (["Enter", " ", "ArrowDown", "ArrowUp", "F4"].includes(key) || typing) {
      event.preventDefault();
      showList(button, choices, value, onpick, label);
      if (typing) typeAhead(key);
    }
    return;
  }
  const last = choices.length - 1;
  const moves = { ArrowDown: openList.active + 1, ArrowUp: openList.active - 1, Home: 0, End: last, PageDown: openList.active + 8, PageUp: openList.active - 8 };
  if (key === "Escape" || (key === "ArrowUp" && event.altKey)) {
    event.preventDefault();
    event.stopPropagation();
    closeList();
  } else if (key in moves) {
    event.preventDefault();
    setActive(Math.max(0, Math.min(last, moves[key])), true);
  } else if (key === "Enter" || key === " ") {
    event.preventDefault();
    pickOption(openList.active);
  } else if (key === "Tab") {
    // The focus moves on and the list closes; looking at the choices does not change the value.
    closeList();
  } else if (typing) {
    event.preventDefault();
    typeAhead(key);
  }
}

/** Typing jumps to the choice that starts with what was typed; the same letter again goes to the next one. */
function typeAhead(key) {
  const list = openList;
  const now = Date.now();
  list.typed = now - list.typedAt > 700 ? key : list.typed + key;
  list.typedAt = now;
  const plain = text => text.normalize("NFD").replace(/[\u0300-\u036f]/g, "").toLowerCase();
  const wanted = plain(list.typed);
  const same = [...wanted].every(c => c === wanted[0]);
  const texts = list.choices.map(([, text]) => plain(text));
  const from = same ? list.active + 1 : list.active;
  const order = texts.map((_, i) => (from + i) % texts.length);
  const found = order.find(i => texts[i].startsWith(same ? wanted[0] : wanted));
  if (found !== undefined) setActive(found, true);
}

function slider(key, min, max, label) {
  const value = el("span", { class: "range-value", "aria-hidden": "true" });
  const input = el("input", {
    type: "range", min, max, step: 10, value: state.config[key], "aria-label": label, "data-fid": "sl-" + key,
    oninput: () => paint(),
    onchange: e => change({ [key]: Number(e.target.value) }, false),
  });
  const paint = () => {
    value.textContent = input.value + " ms";
    input.setAttribute("aria-valuetext", input.value + " ms");
    input.style.setProperty("--filled", String((input.value - min) / (max - min)));
  };
  paint();
  return [input, value];
}

const note = key => (transient.undo?.key === key
  ? el("div", { class: "note" }, transient.undo.text, el("button", { class: "link", "data-fid": "undo", onclick: undoLast }, t("undo")))
  : transient.notes[key] && el("div", { class: "note refused", "data-note": key }, icon("warning"), el("span", null, transient.notes[key])));

/** Puts back the settings as they were before the last removal or import. */
function undoLast() {
  const { key, config } = transient.undo;
  Object.assign(transient, { undo: null, notes: {}, importMessage: "", focus: key === "import" ? "import" : "add-" + key });
  if (page !== (key === "import" ? "about" : key === "custom" ? "characters" : "games")) transient.focus = "@page";
  state.config = JSON.parse(config);
  save();
  invoke("set_window_theme", { theme: state.config.theme });
  announce(t("undone"));
  render();
}

/** Puts a message under a list's input and reads it aloud. */
function tell(key, text) {
  transient.notes[key] = text;
  announce(text);
}

/** Typing again answers the remark, so it goes away without a redraw. */
function forget(key) {
  if (!transient.notes[key]) return;
  delete transient.notes[key];
  document.querySelector(`[data-note="${key}"]`)?.remove();
  document.querySelectorAll('input[aria-invalid="true"]').forEach(input => input.removeAttribute("aria-invalid"));
}

/** A text box whose half-typed content survives a redraw and a change of page. */
function draftInput(fid, props) {
  const input = el("input", { type: "text", spellcheck: false, "data-fid": fid, value: transient.drafts[fid] || "", ...props });
  input.addEventListener("input", () => {
    if (input.value) transient.drafts[fid] = input.value;
    else delete transient.drafts[fid];
  });
  return input;
}

/** What the program would keep of a typed entry: without the quotes and the invisible marks that "Copy as path" adds. */
const cleanEntry = text => text.replace(/[\u200e\u200f\u202a-\u202e\u2066-\u2069]/g, "").trim().replace(/^"+|"+$/g, "").trim();
/** A full path below a drive or a share, as the program requires for a folder of games. */
const isFolderPath = text => /^[a-z]:[\\/]+[^\\/]/i.test(text) || /^\\\\[^\\]+\\[^\\]+/.test(text);

function addRow(key, placeholder, extra) {
  const items = state.config[key];
  const fid = "add-" + key;
  const input = draftInput(fid, { placeholder, "aria-label": placeholder, maxLength: 260 });
  // What is still in the box is what was not taken; a remark about something already added marks nothing.
  if (transient.notes[key] && transient.drafts[fid]) input.setAttribute("aria-invalid", "true");
  const refuse = text => {
    tell(key, text);
    Object.assign(transient, { focus: fid, text: input.value });
    render();
  };
  const add = () => {
    const value = cleanEntry(input.value);
    if (!value) return;
    if (items.some(i => i.toLowerCase() === value.toLowerCase())) return refuse(t("duplicate"));
    if (items.length >= 200) return refuse(t("listFull"));
    if (key === "gameFolders" && !isFolderPath(value)) return refuse(t("folderInvalid"));
    input.value = "";
    delete transient.drafts[fid];
    tell(key, "");
    transient.focus = fid;
    addEntry(key, value);
  };
  input.addEventListener("keydown", e => { if (e.key === "Enter" && !e.repeat) add(); });
  input.addEventListener("input", () => forget(key));
  return [el("div", { class: "add" }, input, el("button", { class: "button", "data-fid": "addbtn-" + key, onclick: add }, t("add")), extra), note(key)];
}

/** Adds to a list and then says what the user could not have guessed: how far the entry reaches. */
async function addEntry(key, value) {
  transient.added = { key, value, before: state.config[key].length };
  change({ [key]: [...state.config[key], value] });
  try {
    if (key === "gameFolders") {
      if (!(await invoke("folder_exists", { path: value }))) tell(key, t("folderMissing"));
    } else {
      const names = await invoke("entry_matches", { entry: value });
      const others = names.filter(name => ![value.toLowerCase(), value.toLowerCase() + ".exe"].includes(name.toLowerCase()));
      if (others.length) tell(key, t("matchesAlso")(others.join(", ")));
    }
  } catch {
    return;
  }
  if (transient.notes[key]) render();
}

function itemRows(key, emptyText) {
  const items = state.config[key];
  if (!items.length) return el("div", { class: "empty" }, emptyText);
  return el("div", { class: "row-list" }, items.map(item => el("div", { class: "row" },
    el("span", { class: "grow", title: item }, item),
    el("button", { class: "icon-button", "data-fid": `rm-${key}-${item}`, title: t("remove"), "aria-label": `${t("remove")} ${item}`, onclick: () => change({ [key]: items.filter(i => i !== item) }, true, { key, text: t("removed")(item) }) }, icon("remove")))));
}

/** The name of a gesture key. A sign key is shown by what it types on the keyboard in use. */
function keyLabel(name) {
  if (name.length === 1) return name.toUpperCase();
  const sign = state.keyLabels[name];
  if (!sign || sign === US_SIGNS[name]) return t("keyNames")[name] || name;
  return `${sign}  ·  ${t("usKey")(US_SIGNS[name])}`;
}

/** A letter that opens the bar with the sets in use, for the examples. */
function exampleKey() {
  const active = state.config.sets.map(id => state.sets.find(s => s.id === id)).filter(Boolean);
  const keys = new Set([...active.flatMap(set => set.entries.map(([key]) => key)), ...Object.keys(state.config.custom)]);
  return ["n", "a", "e", "o", "u", "c", "s"].find(key => keys.has(key)) || [...keys].find(key => key.length === 1) || "n";
}

/** What Enye is doing right now, in a couple of words. */
function statusText() {
  return t({ stopped: "stopped", older: "running", running: "running", paused: "paused", off: "turnedOff" }[state.agent.state]);
}

/** Why Enye held back the last time, as a sentence, or nothing if it never did or the cause is gone. */
function heldText() {
  const { heldWhy, heldProgram } = state.agent;
  if (!heldWhy || !heldProgram) return null;
  if (heldWhy !== "excluded" && heldWhy !== "fullscreen" && isAllowed(heldProgram)) return null;
  return t("held")[heldWhy](heldProgram);
}
const isAllowed = program => state.config.allowedApps.some(entry => entry.toLowerCase() === program.toLowerCase());

/** Key caps in a sentence: "A", "A or B", "A, B or C". */
function keyCaps(names) {
  return names.map((name, i) => [i ? (i === names.length - 1 ? ` ${t("or")} ` : ", ") : "", el("kbd", null, name)]);
}

// ---- Pages -----------------------------------------------------------------

const triggerNames = () => ({ space: t("trSpace"), arrows: t("trArrows"), both: t("trBoth"), hold: t("trHold") });
/** A link, after a description, to the page where the setting lives with its neighbours. */
const pageLink = id => el("button", { class: "link", "data-fid": "go-" + id, onclick: () => { transient.focus = "@page"; goTo(id); } }, t("goTo")(t(TITLES[id])));
const banner = (text, ...actions) => el("div", { class: "banner" }, icon("warning"), el("div", { class: "banner-text" }, text), actions);
const action = (fid, text, onclick, accent) => el("button", { class: "button" + (accent ? " accent" : ""), "data-fid": fid, onclick }, text);

/** What Enye is doing, on top of the first page: the one place that explains "it does not work". */
function statusBlock() {
  const agent = state.agent;
  if (agent.state === "stopped") {
    return banner(state.agentFound ? t("notRunning") : t("agentMissing"),
      state.agentFound && el("button", { class: "button accent", "data-fid": "start", disabled: transient.starting, onclick: startAgent }, transient.starting ? t("starting") : t("start")));
  }
  if (agent.state === "older") return banner(t("olderAgent"), state.agentFound && action("restart", t("restart"), restartAgent, true));
  if (agent.state === "paused") return banner(t("pausedNow"), action("resume", t("resume"), () => setPaused(false), true));
  if (agent.state === "off") return null;
  const held = heldText();
  const notGame = held && ["windows-game", "game-folder"].includes(agent.heldWhy);
  return el("div", { class: "group status" }, card(t("runningNow"), held || t("runningDesc"), [
    notGame && action("not-game", t("notGame"), () => allowProgram(agent.heldProgram)),
    held && agent.heldWhy === "excluded" && action("see-excluded", t("seeList"), () => goTo("games")),
    action("pause", t("pause"), () => setPaused(true)),
  ], { icon: "info" }));
}

const pages = {
  general() {
    const hold = state.config.trigger === "hold";
    return [
      state.configReset && banner(t("configReset")),
      state.agent.otherCopy && banner(t("otherCopy")(state.agent.otherCopy)),
      statusBlock(),
      transient.unapplied && agentUp() && banner(t("unapplied"), state.agentFound && action("restart", t("restart"), restartAgent)),
      state.powertoysActive && banner(t("ptConflict")),
      el("div", { class: "group" },
        toggleCard("enabled", "enabled", hold ? t("enabledDescHold") : t("enabledDesc")),
        card(t("startup"), state.startupBlocked ? t("startupBlocked") : state.startupDisabled ? t("startupDisabled") : t("startupDesc"),
          toggle(state.startup, setStartup, t("startup"), "tg-startup"), { disabled: !state.agentFound || state.startupBlocked }),
        toggleCard("trayIcon", "trayIcon", state.config.trayIcon ? t("trayIconDesc") : t("trayIconOff")),
        !state.config.trayIcon && agentUp() && card(t("quitTitle"), t("quitDesc"), action("quit-agent", t("quit"), quitAgent), { sub: true }),
        card(t("language"), t("languageDesc"), select(state.config.language,
          [["auto", t("langAuto")], ["es", "Español"], ["en", "English"]], v => change({ language: v }), t("language"), "sel-language")),
        card(t("theme"), t("themeDesc"), select(state.config.theme,
          [["auto", t("themeAuto")], ["light", t("themeLight")], ["dark", t("themeDark")]], v => change({ theme: v }), t("theme"), "sel-theme"))),
      el("h2", null, t("commonTitle")),
      el("div", { class: "group" },
        card(t("trHold"), el("span", null, t("holdOnlyDesc"), hold ? "" : " " + t("triggerNow")(triggerNames()[state.config.trigger]), ".", pageLink("activation")),
          toggle(hold, setHoldOnly, t("trHold"), "tg-holdOnly")),
        card(t("sortUsage"), el("span", null, t("sortUsageDesc"), pageLink("bar")),
          toggle(state.config.sortByUsage, v => change({ sortByUsage: v }), t("sortUsage"), "tg-sortByUsage"))),
    ];
  },

  activation() {
    const trigger = state.config.trigger;
    const hold = trigger === "hold";
    const arrows = ["←", "→"];
    const triggerKeys = { space: [t("trSpace")], arrows, both: [t("trSpace"), ...arrows] }[trigger];
    // With the arrows as the activation key, Space types a space instead of moving along the bar.
    const moveKeys = trigger === "arrows" ? arrows : [t("trSpace"), ...arrows];
    return [
      el("div", { class: "group" },
        card(t("trigger"), t("triggerDesc"), select(trigger,
          [["space", t("trSpace")], ["arrows", t("trArrows")], ["both", t("trBoth")], ["hold", t("trHold")]], v => change({ trigger: v }), t("trigger"), "sel-trigger")),
        hold
          ? card(t("holdDelay"), t("holdDelayDesc"), slider("holdDelayMs", 200, 2000, t("holdDelay")))
          : card(t("inputDelay"), t("inputDelayDesc"), slider("inputDelayMs", 100, 1000, t("inputDelay")))),
      el("h2", null, t("howTitle")),
      el("div", { class: "card block" }, el("ol", { class: "steps" },
        el("li", null, t("how1"), " ", el("kbd", null, keyLabel(exampleKey())), "."),
        hold ? el("li", null, t("how2hold")) : el("li", null, t("how2"), " ", keyCaps(triggerKeys), "."),
        el("li", null, t("how3"), " ", keyCaps(moveKeys), "."),
        el("li", null, t("how4")),
        el("li", null, el("kbd", null, "Esc"), " ", t("how5")))),
    ];
  },

  characters() {
    const name = set => (lang() === "es" ? set.nameEs : set.nameEn);
    const active = state.config.sets.map(id => state.sets.find(s => s.id === id)).filter(Boolean);
    const ids = active.map(s => s.id);
    const available = state.sets.filter(s => !ids.includes(s.id));
    const move = (id, by) => {
      const from = ids.indexOf(id);
      const next = ids.filter(other => other !== id);
      next.splice(from + by, 0, id);
      change({ sets: next });
    };
    const mover = (set, by, disabled) => el("button", {
      class: "icon-button", disabled, "data-fid": `${by < 0 ? "up" : "down"}-${set.id}`, title: t(by < 0 ? "moveUp" : "moveDown"),
      "aria-label": `${t(by < 0 ? "moveUp" : "moveDown")}: ${name(set)}`, onclick: () => move(set.id, by),
    }, icon(by < 0 ? "up" : "down"));
    const setCard = (set, index) => {
      const on = index >= 0;
      const preview = [...new Set(set.entries.flatMap(([, chars]) => chars))];
      return card(name(set), el("div", { class: "preview" }, preview.map(c => el("span", null, c))), [
        on && active.length > 1 && [mover(set, -1, index === 0), mover(set, 1, index === active.length - 1)],
        toggle(on, v => change({ sets: v ? [...ids, set.id] : ids.filter(id => id !== set.id) }), name(set), "set-" + set.id),
      ]);
    };

    const custom = Object.entries(state.config.custom);
    const input = draftInput("add-custom", { placeholder: t("addChars"), "aria-label": t("addChars") });
    const addCustom = () => {
      const chars = input.value.split(/\s+/).filter(Boolean);
      if (!chars.length) return;
      const key = transient.customKey;
      const current = state.config.custom[key] || [];
      const next = [...new Set([...current, ...chars])];
      Object.assign(transient, { focus: "add-custom", text: input.value });
      if (chars.some(c => [...c].length > MAX_CUSTOM_CHARS) || next.length > MAX_CUSTOM_PER_KEY) {
        tell("custom", t("customLimit"));
        render();
      } else if (next.length === current.length) {
        tell("custom", t("duplicate"));
        render();
      } else {
        input.value = "";
        delete transient.drafts["add-custom"];
        transient.text = null;
        tell("custom", "");
        change({ custom: { ...state.config.custom, [key]: next } });
      }
    };
    input.addEventListener("keydown", e => { if (e.key === "Enter" && !e.repeat) addCustom(); });
    input.addEventListener("input", () => forget("custom"));
    const removeCustom = (key, ch) => {
      const next = { ...state.config.custom, [key]: state.config.custom[key].filter(c => c !== ch) };
      if (!next[key].length) delete next[key];
      change({ custom: next }, true, { key: "custom", text: t("removed")(ch) });
    };
    return [
      el("p", { class: "lead" }, t("setsLead")),
      el("h2", null, t("setsActive")),
      active.length
        ? el("div", { class: "group" }, active.map(setCard))
        : el("div", { class: "card block" }, el("div", { class: "empty" }, t("noSets"))),
      available.length > 0 && el("h2", null, t("setsAvailable")),
      available.length > 0 && el("div", { class: "group" }, available.map(set => setCard(set, -1))),
      el("h2", null, t("customTitle")),
      el("div", { class: "card block" },
        el("div", { class: "card-desc" }, state.config.sortByUsage ? t("customLeadSorted") : t("customLead")),
        el("div", { class: "add" },
          select(transient.customKey, state.keyNames.map(k => [k, keyLabel(k)]), v => { transient.customKey = v; render(); }, t("key"), "sel-key"),
          input, el("button", { class: "button", "data-fid": "addbtn-custom", onclick: addCustom }, t("add"))),
        note("custom"),
        custom.length
          ? el("div", { class: "row-list" }, custom.map(([key, chars]) => el("div", { class: "row" },
              el("span", { class: "key" }, keyLabel(key)),
              el("div", { class: "chips grow" }, chars.map(c => el("span", { class: "chip" }, el("span", null, c),
                el("button", { "data-fid": `rmc-${key}-${c}`, title: t("remove"), "aria-label": `${t("remove")} ${c}`, onclick: () => removeCustom(key, c) }, icon("close"))))))))
          : el("div", { class: "empty" }, t("noCustom"))),
    ];
  },

  bar() {
    const names = t("positions");
    // Only a bar opened with an arrow has a middle to start from.
    const arrowsOpen = ["arrows", "both"].includes(state.config.trigger);
    return [
      el("div", { class: "group" },
        toggleCard("atCaret", "atCaret", t("atCaretDesc")),
        card(t("position"), state.config.atCaret ? t("positionFallback") : t("positionDesc"), [
          el("span", { class: "value-label" }, names[state.config.position]),
          el("div", { class: "screen", role: "group", "aria-label": t("position") },
            POSITIONS.map(([id, cls]) => el("button", {
              class: cls, "data-fid": "pos-" + id, title: names[id], "aria-label": names[id], "aria-pressed": String(state.config.position === id), onclick: () => change({ position: id }),
            }))),
        ]),
        card(t("barSize"), t("barSizeDesc"), select(state.config.barSize,
          [["small", t("sizeSmall")], ["medium", t("sizeMedium")], ["large", t("sizeLarge")]], v => change({ barSize: v }), t("barSize"), "sel-bar-size")),
        toggleCard("sortByUsage", "sortUsage", t("sortUsageDesc")),
        toggleCard("startFromLeft", "fromLeft", arrowsOpen ? t("fromLeftDesc") : t("fromLeftOff"), { disabled: !arrowsOpen }),
        toggleCard("showDescription", "describe", t("describeDesc"))),
    ];
  },

  games() {
    const off = !state.config.gameMode;
    const open = Boolean(transient.picker);
    const pickerButton = el("button", { class: "button", "data-fid": "picker", "aria-expanded": String(open), onclick: togglePicker }, open ? t("pickClose") : t("pickOpen"));
    const closeOnEscape = e => {
      if (e.key !== "Escape") return;
      transient.picker = null;
      transient.focus = "picker";
      render();
    };
    const folders = el("div", { class: "card block" },
      el("div", { class: "card-desc" }, t("ownFoldersLead")),
      addRow("gameFolders", t("folderPath")), itemRows("gameFolders", t("noFolders")));
    const allowed = el("div", { class: "card block" },
      el("div", { class: "card-desc" }, t("allowedLead")),
      addRow("allowedApps", t("exeName")), itemRows("allowedApps", t("noAllowed")));
    const counted = key => (state.config[key].length ? el("span", { class: "count" }, String(state.config[key].length)) : null);
    return [
      el("div", { class: "group" },
        toggleCard("gameMode", "gameMode", t("gameModeDesc"), { icon: "games" }),
        toggleCard("detectWindowsGames", "winGames", t("winGamesDesc")(state.gamesKnown), { sub: true, disabled: off }),
        toggleCard("detectGameFolders", "folders", t("foldersDesc"), { sub: true, disabled: off }),
        toggleCard("detectFullscreen", "fullscreen", t("fullscreenDesc"), { sub: true, disabled: off })),
      el("h2", null, t("ownFolders")),
      off || !state.config.detectGameFolders ? disable(folders) : folders,
      el("h2", null, t("allowed"), counted("allowedApps")),
      off ? disable(allowed) : allowed,
      el("h2", null, t("excluded"), counted("excludedApps")),
      el("div", { class: "card block" },
        el("div", { class: "card-desc" }, t("excludedLead")),
        addRow("excludedApps", t("exeName"), pickerButton),
        open && el("div", { class: "picker", role: "group", "aria-label": t("pickerLabel"), onkeydown: closeOnEscape }, transient.picker.length
          ? transient.picker.map((app, i) => el("button", { "data-fid": "pick-" + i, onclick: () => pickApp(app.exe) }, el("span", { class: "mono" }, app.exe), el("small", null, app.title)))
          : el("div", { class: "empty" }, t("noApps"))),
        itemRows("excludedApps", t("noExcluded"))),
    ];
  },

  about() {
    const confirming = transient.importConfirm;
    const agent = state.agent;
    // A held Enter must not walk through "Import" and "Replace" on its own.
    const once = e => { if (e.repeat) e.preventDefault(); };
    const ask = on => { transient.importConfirm = on; transient.focus = on ? "import-cancel" : "import"; render(); };
    return [
      el("div", { class: "group" },
        card("Enye", [`${t("version")} ${state.version}`, transient.update.note && ` · ${t(transient.update.note)}`].filter(Boolean).join(""),
          el("button", { class: "button", "data-fid": "find-update", disabled: transient.update.busy, onclick: () => findUpdate(true) }, t("updateFind"))),
        toggleCard("checkUpdates", "updateAuto", t("updateAutoDesc")),
        card(t("guide"), t("guideDesc"), action("guide", t("open"), openGuide)),
        state.powertoysFound && card(t("importTitle"), confirming ? t("importConfirm") : transient.importMessage || t("importDesc"), confirming
          ? [el("button", { class: "button accent", "data-fid": "import-replace", onkeydown: once, onclick: importPowerToys }, t("importReplace")),
             el("button", { class: "button", "data-fid": "import-cancel", onkeydown: once, onclick: () => ask(false) }, t("cancel"))]
          : [transient.undo?.key === "import" && el("button", { class: "button", "data-fid": "undo", onclick: undoLast }, t("undo")),
             el("button", { class: "button", "data-fid": "import", onkeydown: once, onclick: () => ask(true) }, t("importButton"))]),
        card(state.portable ? t("portableFolder") : t("configFolder"),
          el("div", null, el("span", { class: "mono" }, state.configDir), state.portable && el("div", null, t("portableDesc"))), null)),
      el("h2", null, t("diagTitle")),
      el("div", { class: "card block" },
        el("div", { class: "card-desc" }, t("diagLead")),
        el("dl", { class: "facts" },
          el("dt", null, t("diagState")), el("dd", null, statusText() + (agent.state === "older" ? ` · ${t("diagOlder")}` : "") + (agent.elevated ? ` · ${t("diagElevated")}` : "") + (agent.elevated && agent.factory ? ` · ${t("diagFactory")}` : "")),
          agentUp() && agent.state !== "older" && [
            el("dt", null, t("diagHeld")), el("dd", null, heldText() || t("diagNever")),
            el("dt", null, t("diagCounts")), el("dd", null, t("diagCountsText")(agent)),
          ])),
      el("h2", null, t("privacyTitle")),
      el("div", { class: "card block" }, el("div", { class: "card-desc" }, t("privacy"))),
    ];
  },
};

// ---- Updates ---------------------------------------------------------------

/** What was found, over every page, until it is installed or put off. */
function updateBanner() {
  const { version, busy, failed, wait } = transient.update;
  if (!version) return null;
  const text = busy ? t("updateBusy") : failed ? t("updateFailed") : wait ? t("updateWait") : t("updateFound")(version);
  return el("div", { class: "banner quiet", role: "status" }, icon("info"), el("div", { class: "banner-text" }, text), !busy && [
    action("update-later", t("updateLater"), () => { transient.update = {}; transient.focus = "@page"; render(); }),
    failed ? action("update-page", t("updatePage"), async () => { if (!(await invoke("open_releases"))) fail("actionError"); })
      : action("update-now", t("updateNow"), installUpdate, true),
  ]);
}

/** `asked`: the person pressed the button, so "nothing new" and a failure are said too. */
async function findUpdate(asked) {
  if (transient.update.busy || transient.update.version) return;
  transient.update = { note: asked ? "updateLooking" : "" };
  if (asked) render();
  try {
    const { version } = await invoke("find_update");
    transient.update = { version, note: version || !asked ? "" : "updateNone" };
  } catch {
    transient.update = { note: asked ? "updateNoAnswer" : "" };
  }
  if (asked && transient.update.note) announce(t(transient.update.note));
  if (asked || transient.update.version) render();
}

async function installUpdate() {
  const { version } = transient.update;
  // The window closes at the end: nothing half typed or unsaved may be lost with it.
  if (pendingWork()) {
    transient.update = { version, wait: true };
    return render();
  }
  transient.update = { version, busy: true };
  render();
  try {
    await invoke("install_update");
  } catch {
    transient.update = { version, failed: true };
    render();
  }
}

// ---- Actions ---------------------------------------------------------------

/** The things that can change behind the window's back: read again when it gets the focus. */
async function refresh() {
  try {
    const fresh = await invoke("refresh");
    const { stamp, ...rest } = fresh;
    const changed = Object.entries(rest).some(([key, value]) => state[key] !== value);
    Object.assign(state, rest);
    // Another program wrote the settings (another copy's window, an import, an editor): show those.
    if (stamp !== state.stamp && !saving && !unsaved && !transient.saveFailed) return reloadConfig(null);
    if (changed) render();
  } catch {
    // Nothing to show: the next focus tries again.
  }
}

async function setStartup(enabled) {
  try {
    const done = await invoke("set_startup", { enabled });
    const { stamp: _stamp, ...fresh } = await invoke("refresh");
    Object.assign(state, fresh);
    if (!done) return fail("startupError");
    solved();
  } catch (error) {
    return fail("startupError", error);
  }
  render();
}

/** "Just hold the letter" is one of the activation keys; turning it off goes back to the one before. */
function setHoldOnly(on) {
  if (on) transient.holdBefore = state.config.trigger === "hold" ? "space" : state.config.trigger;
  change({ trigger: on ? "hold" : transient.holdBefore });
}

/** Asks the running copy for its state. Redraws only when something changed. */
async function pollAgent() {
  if (document.hidden) return;
  let agent;
  try {
    agent = await invoke("agent_state", { counts: page === "about" });
  } catch {
    return;
  }
  if (JSON.stringify(agent) === JSON.stringify(state.agent)) return;
  const spoken = agent.state !== state.agent.state;
  state.agent = agent;
  if (agent.state === "stopped") transient.unapplied = false;
  if (spoken) announce(`Enye: ${statusText()}`);
  if (openList) renderWhenListCloses = true;
  else render();
}

/** Waits for the running copy to reach (or leave) a state, for as long as starting a program can take. */
async function waitForAgent(done) {
  for (const wait of [150, 300, 500, 900, 1500]) {
    await sleep(wait);
    state.agent = await invoke("agent_state", { counts: false });
    if (done(state.agent.state)) return true;
  }
  return false;
}

async function startAgent() {
  transient.starting = true;
  transient.focus = "@page";
  render();
  let started = false;
  try {
    started = (await invoke("start_agent")) && (await waitForAgent(now => now !== "stopped"));
  } catch {
    started = false;
  }
  transient.starting = false;
  if (!started) return fail("startError");
  solved();
  announce(`Enye: ${statusText()}`);
  render();
}

async function setPaused(paused) {
  transient.focus = paused ? "@page" : "pause";
  try {
    const sent = await invoke("pause_agent", { paused });
    if (!sent || !(await waitForAgent(now => (now === "paused") === paused))) return fail("actionError");
    solved();
  } catch (error) {
    return fail("actionError", error);
  }
  announce(`Enye: ${statusText()}`);
  render();
}

async function quitAgent() {
  transient.focus = "@page";
  try {
    if (!(await invoke("quit_agent")) || !(await waitForAgent(now => now === "stopped"))) return fail("actionError");
    solved();
  } catch (error) {
    return fail("actionError", error);
  }
  transient.unapplied = false;
  announce(`Enye: ${statusText()}`);
  render();
}

/** Closes the running copy and starts the one next to this window: after an update, or when a change did not reach it. */
async function restartAgent() {
  transient.focus = "@page";
  try {
    await invoke("quit_agent");
    await waitForAgent(now => now === "stopped");
  } catch {
    // Starting says whether it worked.
  }
  transient.unapplied = false;
  return startAgent();
}

/** "Not a game": this program is never held back as one again. */
function allowProgram(program) {
  transient.focus = "@page";
  if (!isAllowed(program)) change({ allowedApps: [...state.config.allowedApps, program] }, true, { key: "allowedApps", text: t("allowedNow")(program) });
}

async function togglePicker() {
  try {
    transient.picker = transient.picker ? null : await invoke("running_apps");
    delete transient.notes.excludedApps;
    transient.focus = transient.picker?.length ? "pick-0" : "picker";
    solved();
    render();
  } catch (error) {
    fail("actionError", error);
  }
}

function pickApp(exe) {
  transient.picker = null;
  transient.focus = "add-excludedApps";
  const items = state.config.excludedApps;
  if (items.some(i => i.toLowerCase() === exe.toLowerCase())) {
    tell("excludedApps", t("duplicate"));
    render();
  } else {
    tell("excludedApps", "");
    addEntry("excludedApps", exe);
  }
}

async function openGuide() {
  try {
    if (!(await invoke("open_guide"))) return fail("actionError");
    if (transient.error) {
      solved();
      render();
    }
  } catch (error) {
    fail("actionError", error);
  }
}

async function importPowerToys() {
  transient.importConfirm = false;
  transient.focus = "import";
  const before = JSON.stringify(state.config);
  try {
    const result = await invoke("import_powertoys");
    state.config = result.config;
    state.stamp = result.stamp;
    transient.unapplied = !result.applied;
    // Undo goes back to what there was before the first import, however many times it is repeated.
    if (JSON.stringify(result.config) !== before) {
      transient.undo = { key: "import", config: transient.undo?.key === "import" ? transient.undo.config : before };
    }
    transient.importMessage = t("importDone") + (result.skippedSets.length ? " " + t("importSkipped") + result.skippedSets.join(", ") + "." : "");
    invoke("set_window_theme", { theme: state.config.theme });
  } catch (error) {
    transient.importMessage = error === "not-found" ? t("importMissing") : `${t("importError")} (${error})`;
  }
  announce(transient.importMessage);
  render();
}

/** Something that closing the window now would lose. */
const pendingWork = () => saving || unsaved || transient.saveFailed || state.configUnreadable || Object.keys(transient.drafts).length > 0;

/** Minimising closes the window and leaves Enye in the notification area, unless something here still needs the user. */
window.enyeMinimized = async () => {
  if (pendingWork() || transient.undo || transient.importConfirm || transient.update.busy) return;
  try {
    await invoke("close_to_tray");
  } catch {
    // The window stays minimised.
  }
};

// ---- Rendering -------------------------------------------------------------

/** Remembers which control has the keyboard, so a redraw does not throw the user back to the top. */
function focusMark() {
  const node = document.activeElement;
  const root = node?.closest("nav, main");
  if (!root || node === root) return null;
  const text = node.type === "text";
  return {
    root: root.id, fid: node.dataset.fid, index: [...root.querySelectorAll(CONTROLS)].indexOf(node),
    text: text ? node.value : null, caret: text ? [node.selectionStart, node.selectionEnd] : null,
  };
}

function restoreFocus(mark) {
  const { focus: wanted, text: kept } = transient;
  Object.assign(transient, { focus: null, text: null });
  if (!mark && !wanted) return;
  const main = document.getElementById("page");
  // The control that was used is gone (a notice with its button): the page takes the keyboard, not a neighbour
  // that the next key would change by surprise.
  if (wanted === "@page") return main.focus({ preventScroll: true });
  const root = document.getElementById(mark ? mark.root : "page");
  const controls = [...root.querySelectorAll(CONTROLS)];
  const fid = wanted || mark.fid;
  let target = fid ? controls.find(c => c.dataset.fid === fid) : null;
  // A control that ended up disabled (the first "move up") hands over to its enabled neighbour.
  if (target?.disabled) target = [...target.parentElement.querySelectorAll(CONTROLS)].find(c => !c.disabled);
  if (!target && mark) target = controls.slice(mark.index).find(c => !c.disabled) || controls.findLast(c => !c.disabled);
  if (!target) return;
  // Text being typed survives the redraw; text that was just refused comes back selected, ready to be replaced.
  const same = mark && mark.fid === target.dataset.fid;
  if (target.type === "text" && !target.value && (kept || (same && mark.text))) target.value = kept || mark.text;
  target.focus({ preventScroll: !wanted });
  if (target.type !== "text") return;
  if (kept) target.select();
  else if (same && mark.caret) target.setSelectionRange(...mark.caret);
}

function goTo(id) {
  page = id;
  // The undo of the last change stays until the next change: going to look at what was imported must not lose it.
  Object.assign(transient, { picker: null, importConfirm: false, notes: {}, error: "" });
  render();
  document.getElementById("page").scrollTop = 0;
  if (id === "about") pollAgent();
}

function render() {
  if (openList) {
    renderWhenListCloses = false;
    closeList();
  }
  const mark = focusMark();
  applyTheme();
  descriptions = 0;
  const nav = document.getElementById("nav");
  nav.setAttribute("aria-label", t("sections"));
  const navItem = id => el("button", { class: "nav-item", "data-fid": "nav-" + id, "aria-current": id === page ? "page" : null, title: narrow.matches ? t(TITLES[id]) : null, onclick: () => goTo(id) },
    icon(id), el("span", null, t(TITLES[id])));
  const status = statusText();
  const dot = { running: " on", older: " on", paused: " paused" }[state.agent.state] || "";
  nav.replaceChildren(
    el("div", { class: "brand", title: narrow.matches ? `Enye: ${status}` : null },
      el("div", { class: "brand-mark", "aria-hidden": "true" }, "ñ"),
      el("div", { class: "brand-text" },
        el("div", { class: "brand-name" }, "Enye"),
        el("div", { class: "brand-state" }, el("span", { class: "dot" + dot }), status))),
    ...PAGES.slice(0, 5).map(navItem), el("div", { class: "nav-spacer" }), navItem("about"));
  const main = document.getElementById("page");
  // Nothing can be changed while an update is being installed: the window is about to close.
  main.inert = nav.inert = Boolean(transient.update.busy);
  const scroll = main.scrollTop;
  const closeError = () => { transient.error = ""; transient.focus = "@page"; render(); };
  // Settings that could not be read are not shown as if they were the user's: nothing here may be saved over them.
  const body = state.configUnreadable
    ? [el("div", { class: "banner error", role: "alert" }, icon("error"), el("div", { class: "banner-text" }, t("configUnreadable")), action("reload", t("retry"), () => reloadConfig(null)))]
    : [
      transient.saveFailed && el("div", { class: "banner error", role: "alert" }, icon("error"),
        el("div", { class: "banner-text" }, `${t("saveError")} (${transient.saveFailed})`), action("retry-save", t("retry"), () => { transient.focus = "@page"; save(); })),
      updateBanner(),
      transient.error && el("div", { class: "banner error", role: "alert" }, icon("error"), el("div", { class: "banner-text" }, transient.error),
        el("button", { class: "icon-button", "data-fid": "close-error", title: t("close"), "aria-label": t("close"), onclick: closeError }, icon("close"))),
      // The undo of a change made on another page stays within reach.
      transient.undo && page !== { import: "about", custom: "characters" }[transient.undo.key] && !(LISTS.includes(transient.undo.key) && page === "games") &&
        el("div", { class: "banner quiet" }, icon("info"), el("div", { class: "banner-text" }, transient.undo.text || t("importDone")), action("undo", t("undo"), undoLast)),
      ...pages[page]().flat(Infinity).filter(Boolean),
    ];
  main.replaceChildren(el("h1", null, t(TITLES[page])), ...body.filter(Boolean));
  main.scrollTop = scroll;
  restoreFocus(mark);
}

async function boot() {
  state = await invoke("load_state");
  await invoke("set_window_theme", { theme: state.config.theme });
  matchMedia("(prefers-color-scheme: dark)").addEventListener("change", render);
  narrow.addEventListener("change", render);
  window.addEventListener("focus", () => { refresh(); pollAgent(); });
  // The list is part of the page: it goes away with whatever moves the page under it.
  window.addEventListener("blur", closeList);
  window.addEventListener("resize", closeList);
  document.getElementById("page").addEventListener("scroll", e => {
    if (openList && e.target.scrollTop !== openList.scrolled) closeList();
  });
  document.addEventListener("mousedown", e => {
    if (openList && !openList.layer.contains(e.target) && !openList.button.contains(e.target)) closeList();
  }, true);
  setInterval(() => pollAgent(), 1000);
  render();
  // The window is hidden until now. Asking for a size makes the browser lay the page out first.
  document.body.getBoundingClientRect();
  await invoke("page_ready");
  if (state.config.checkUpdates && !state.configUnreadable) findUpdate(false);
}

boot();
