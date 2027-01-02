// Settings window logic: plain DOM, no framework. Every change is saved at once.
"use strict";

const invoke = window.__TAURI__.core.invoke;
const ICONS = {
  general: "\uE713", activation: "\uE765", characters: "\uE8D2", bar: "\uE90E", games: "\uE7FC", about: "\uE946",
  warning: "\uE7BA", error: "\uEA39", remove: "\uE74D", close: "\uE711", up: "\uE70E", down: "\uE70D",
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
const CONTROLS = "button, input, select";
const narrow = matchMedia("(max-width: 760px)");
const sleep = ms => new Promise(resolve => setTimeout(resolve, ms));

let state = null;
let page = "general";
let saveTimer = 0;
let descriptions = 0;
/** Things that live only while the window is open: open lists, messages, what to focus next. */
let transient = { picker: null, importMessage: "", importConfirm: false, customKey: "a", error: "", notes: {}, undo: null, starting: false, focus: null, text: null };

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

function save() {
  clearTimeout(saveTimer);
  saveTimer = setTimeout(async () => {
    const sent = JSON.stringify(state.config);
    try {
      const stored = await invoke("save_config", { config: state.config });
      if (JSON.stringify(state.config) !== sent) return; // a newer change is already on its way
      state.config = stored;
      const adjusted = JSON.stringify(stored) !== sent;
      if (transient.error || adjusted) {
        transient.error = "";
        render();
      }
    } catch (error) {
      fail("saveError", error);
    }
  }, 150);
}

/** `undo` ({ key, text }) offers to take this change back, next to the list it came from. */
function change(patch, rerender = true, undo = null) {
  const before = undo && JSON.stringify(state.config);
  Object.assign(state.config, patch);
  // A remark about the previous attempt no longer applies once something else changes.
  transient.notes = {};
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
  const id = typeof desc === "string" ? `desc-${++descriptions}` : null;
  const node = el("div", { class: "card" + (options.sub ? " sub" : "") },
    options.icon && icon(options.icon),
    el("div", { class: "card-text" }, el("div", { class: "card-title" }, title), desc && el("div", { class: "card-desc", id }, desc)),
    el("div", { class: "card-control" }, control));
  if (id) node.querySelector(".card-control :is(input, select)")?.setAttribute("aria-describedby", id);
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
  return card(t(title), desc, toggle(state.config[key], v => change({ [key]: v }), t(title)), options);
}

function select(value, choices, onchange, label) {
  return el("select", { "aria-label": label, onchange: e => onchange(e.target.value) },
    choices.map(([id, text]) => el("option", { value: id, selected: id === value }, text)));
}

function slider(key, min, max, label) {
  const value = el("span", { class: "range-value", "aria-hidden": "true" });
  const input = el("input", {
    type: "range", min, max, step: 10, value: state.config[key], "aria-label": label,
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
  : transient.notes[key] && el("div", { class: "note", "data-note": key }, transient.notes[key]));

/** Puts back the settings as they were before the last removal or import. */
function undoLast() {
  const { key, config } = transient.undo;
  Object.assign(transient, { undo: null, notes: {}, importMessage: "", focus: key === "import" ? "import" : "add-" + key });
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
}

function addRow(key, placeholder, extra) {
  const items = state.config[key];
  const input = el("input", { type: "text", placeholder, "aria-label": placeholder, spellcheck: false, maxLength: 260, "data-fid": "add-" + key });
  const add = () => {
    const value = input.value.trim();
    if (!value) return;
    if (items.some(i => i.toLowerCase() === value.toLowerCase())) {
      tell(key, t("duplicate"));
      Object.assign(transient, { focus: "add-" + key, text: input.value });
      render();
      return;
    }
    input.value = "";
    tell(key, "");
    transient.focus = "add-" + key;
    change({ [key]: [...items, value] });
  };
  input.addEventListener("keydown", e => { if (e.key === "Enter") add(); });
  input.addEventListener("input", () => forget(key));
  return [el("div", { class: "add" }, input, el("button", { class: "button", onclick: add }, t("add")), extra), note(key)];
}

function itemRows(key, emptyText) {
  const items = state.config[key];
  if (!items.length) return el("div", { class: "empty" }, emptyText);
  return el("div", { class: "row-list" }, items.map(item => el("div", { class: "row" },
    el("span", { class: "grow", title: item }, item),
    el("button", { class: "icon-button", title: t("remove"), "aria-label": `${t("remove")} ${item}`, onclick: () => change({ [key]: items.filter(i => i !== item) }, true, { key, text: t("removed")(item) }) }, icon("remove")))));
}

const keyLabel = name => (name.length === 1 ? name.toUpperCase() : t("keyNames")[name] || name);

/** Key caps in a sentence: "A", "A or B", "A, B or C". */
function keyCaps(names) {
  return names.map((name, i) => [i ? (i === names.length - 1 ? ` ${t("or")} ` : ", ") : "", el("kbd", null, name)]);
}

// ---- Pages -----------------------------------------------------------------

const pages = {
  general() {
    return [
      state.configReset && el("div", { class: "banner" }, icon("warning"), el("div", { class: "banner-text" }, t("configReset"))),
      !state.agentRunning && el("div", { class: "banner" }, icon("warning"),
        el("div", { class: "banner-text" }, state.agentFound ? t("notRunning") : t("agentMissing")),
        state.agentFound && el("button", { class: "button accent", disabled: transient.starting, onclick: startAgent }, transient.starting ? t("starting") : t("start"))),
      state.powertoysActive && el("div", { class: "banner" }, icon("warning"), el("div", { class: "banner-text" }, t("ptConflict"))),
      el("div", { class: "group" },
        toggleCard("enabled", "enabled", t("enabledDesc")),
        card(t("startup"), state.startupBlocked ? t("startupBlocked") : t("startupDesc"), toggle(state.startup, setStartup, t("startup")),
          { disabled: !state.agentFound || state.startupBlocked }),
        card(t("language"), t("languageDesc"), select(state.config.language,
          [["auto", t("langAuto")], ["es", "Español"], ["en", "English"]], v => change({ language: v }), t("language"))),
        card(t("theme"), t("themeDesc"), select(state.config.theme,
          [["auto", t("themeAuto")], ["light", t("themeLight")], ["dark", t("themeDark")]], v => change({ theme: v }), t("theme")))),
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
          [["space", t("trSpace")], ["arrows", t("trArrows")], ["both", t("trBoth")], ["hold", t("trHold")]], v => change({ trigger: v }), t("trigger"))),
        hold
          ? card(t("holdDelay"), t("holdDelayDesc"), slider("holdDelayMs", 200, 2000, t("holdDelay")))
          : card(t("inputDelay"), t("inputDelayDesc"), slider("inputDelayMs", 100, 1000, t("inputDelay")))),
      el("h2", null, t("howTitle")),
      el("div", { class: "card block" }, el("ol", { class: "steps" },
        el("li", null, t("how1"), " ", el("kbd", null, "N"), "."),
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
    const input = el("input", { type: "text", placeholder: t("addChars"), "aria-label": t("addChars"), spellcheck: false, "data-fid": "add-custom" });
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
        transient.text = null;
        tell("custom", "");
        change({ custom: { ...state.config.custom, [key]: next } });
      }
    };
    input.addEventListener("keydown", e => { if (e.key === "Enter") addCustom(); });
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
        el("div", { class: "card-desc" }, t("customLead")),
        el("div", { class: "add" },
          select(transient.customKey, state.keyNames.map(k => [k, keyLabel(k)]), v => { transient.customKey = v; }, t("key")),
          input, el("button", { class: "button", onclick: addCustom }, t("add"))),
        note("custom"),
        custom.length
          ? el("div", { class: "row-list" }, custom.map(([key, chars]) => el("div", { class: "row" },
              el("span", { class: "key" }, keyLabel(key)),
              el("div", { class: "chips grow" }, chars.map(c => el("span", { class: "chip" }, el("span", null, c),
                el("button", { title: t("remove"), "aria-label": `${t("remove")} ${c}`, onclick: () => removeCustom(key, c) }, icon("close"))))))))
          : el("div", { class: "empty" }, t("noCustom"))),
    ];
  },

  bar() {
    const names = t("positions");
    // Only a bar opened with an arrow has a middle to start from.
    const arrowsOpen = ["arrows", "both"].includes(state.config.trigger);
    return [
      el("div", { class: "group" },
        card(t("position"), t("positionDesc"), [
          el("span", { class: "value-label" }, names[state.config.position]),
          el("div", { class: "screen", role: "group", "aria-label": t("position") },
            POSITIONS.map(([id, cls]) => el("button", {
              class: cls, title: names[id], "aria-label": names[id], "aria-pressed": String(state.config.position === id), onclick: () => change({ position: id }),
            }))),
        ]),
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
    return [
      el("div", { class: "group" },
        toggleCard("gameMode", "gameMode", t("gameModeDesc"), { icon: "games" }),
        toggleCard("detectWindowsGames", "winGames", t("winGamesDesc")(state.gamesKnown), { sub: true, disabled: off }),
        toggleCard("detectGameFolders", "folders", t("foldersDesc"), { sub: true, disabled: off }),
        toggleCard("detectFullscreen", "fullscreen", t("fullscreenDesc"), { sub: true, disabled: off })),
      el("h2", null, t("ownFolders")),
      off || !state.config.detectGameFolders ? disable(folders) : folders,
      el("h2", null, t("excluded"), state.config.excludedApps.length ? el("span", { class: "count" }, String(state.config.excludedApps.length)) : null),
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
    return [
      el("div", { class: "group" },
        card("Enye", `${t("version")} ${state.version}`, null),
        card(t("guide"), t("guideDesc"), el("button", { class: "button", onclick: openGuide }, t("open"))),
        state.powertoysFound && card(t("importTitle"), confirming ? t("importConfirm") : transient.importMessage || t("importDesc"), confirming
          ? [el("button", { class: "button accent", "data-fid": "import", onclick: importPowerToys }, t("importReplace")),
             el("button", { class: "button", onclick: () => { transient.importConfirm = false; transient.focus = "import"; render(); } }, t("cancel"))]
          : [transient.undo?.key === "import" && el("button", { class: "button", "data-fid": "undo", onclick: undoLast }, t("undo")),
             el("button", { class: "button", "data-fid": "import", onclick: () => { transient.importConfirm = true; transient.focus = "import"; render(); } }, t("importButton"))]),
        card(state.portable ? t("portableFolder") : t("configFolder"),
          el("div", null, el("span", { class: "mono" }, state.configDir), state.portable && el("div", null, t("portableDesc"))), null)),
      el("h2", null, t("privacyTitle")),
      el("div", { class: "card block" }, el("div", { class: "card-desc" }, t("privacy"))),
    ];
  },
};

// ---- Actions ---------------------------------------------------------------

async function setStartup(enabled) {
  try {
    const done = await invoke("set_startup", { enabled });
    state.startup = (await invoke("load_state")).startup;
    if (!done) return fail("startupError");
  } catch (error) {
    return fail("startupError", error);
  }
  render();
}

async function startAgent() {
  transient.starting = true;
  render();
  let started = false;
  try {
    started = await invoke("start_agent");
    // The agent needs a moment to create its window; give it a few chances before calling it a failure.
    for (const wait of [300, 500, 900, 1500]) {
      if (!started || state.agentRunning) break;
      await sleep(wait);
      state.agentRunning = await invoke("agent_running");
    }
  } catch {
    started = false;
  }
  transient.starting = false;
  if (started && state.agentRunning) {
    announce(t("running"));
    render();
  } else {
    fail("startError");
  }
}

async function refreshAgent() {
  const running = await invoke("agent_running");
  if (running !== state.agentRunning) {
    state.agentRunning = running;
    render();
  }
}

async function togglePicker() {
  try {
    transient.picker = transient.picker ? null : await invoke("running_apps");
    delete transient.notes.excludedApps;
    transient.focus = transient.picker?.length ? "pick-0" : "picker";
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
    change({ excludedApps: [...items, exe] });
  }
}

async function openGuide() {
  try {
    if (!(await invoke("open_guide"))) fail("actionError");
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
    transient.undo = { key: "import", config: before };
    transient.importMessage = t("importDone") + (result.skippedSets.length ? " " + t("importSkipped") + result.skippedSets.join(", ") + "." : "");
    invoke("set_window_theme", { theme: state.config.theme });
  } catch (error) {
    transient.importMessage = error === "not-found" ? t("importMissing") : `${t("importError")} (${error})`;
  }
  announce(transient.importMessage);
  render();
}

// ---- Rendering -------------------------------------------------------------

/** Remembers which control has the keyboard, so a redraw does not throw the user back to the top. */
function focusMark() {
  const node = document.activeElement;
  const root = node?.closest("nav, main");
  if (!root || node === root) return null;
  return { root: root.id, fid: node.dataset.fid, index: [...root.querySelectorAll(CONTROLS)].indexOf(node), text: node.type === "text" ? node.value : null };
}

function restoreFocus(mark) {
  const { focus: wanted, text: kept } = transient;
  Object.assign(transient, { focus: null, text: null });
  if (!mark && !wanted) return;
  const root = document.getElementById(mark ? mark.root : "page");
  const controls = [...root.querySelectorAll(CONTROLS)];
  const fid = wanted || mark.fid;
  let target = fid ? controls.find(c => c.dataset.fid === fid) : null;
  // A control that ended up disabled (the first "move up") hands over to its enabled neighbour.
  if (target?.disabled) target = [...target.parentElement.querySelectorAll(CONTROLS)].find(c => !c.disabled);
  if (!target && mark) target = controls.slice(mark.index).find(c => !c.disabled) || controls.findLast(c => !c.disabled);
  if (!target) return;
  // Text being typed survives the redraw; text that was just refused comes back selected, ready to be replaced.
  const typed = mark && mark.fid === target.dataset.fid ? mark.text : null;
  if (target.type === "text" && !target.value && (kept || typed)) target.value = kept || typed;
  target.focus({ preventScroll: !wanted });
  if (kept && target.type === "text") target.select();
}

function goTo(id) {
  page = id;
  Object.assign(transient, { picker: null, importConfirm: false, importMessage: "", notes: {}, undo: null, error: "" });
  render();
  document.getElementById("page").scrollTop = 0;
}

function render() {
  const mark = focusMark();
  applyTheme();
  descriptions = 0;
  const nav = document.getElementById("nav");
  nav.setAttribute("aria-label", t("sections"));
  const navItem = id => el("button", { class: "nav-item", "aria-current": id === page ? "page" : null, title: narrow.matches ? t(TITLES[id]) : null, onclick: () => goTo(id) },
    icon(id), el("span", null, t(TITLES[id])));
  const status = state.agentRunning ? t("running") : t("stopped");
  nav.replaceChildren(
    el("div", { class: "brand", title: narrow.matches ? `Enye: ${status}` : null },
      el("div", { class: "brand-mark", "aria-hidden": "true" }, "ñ"),
      el("div", { class: "brand-text" },
        el("div", { class: "brand-name" }, "Enye"),
        el("div", { class: "brand-state" }, el("span", { class: "dot" + (state.agentRunning ? " on" : "") }), status))),
    ...PAGES.slice(0, 5).map(navItem), el("div", { class: "nav-spacer" }), navItem("about"));
  const main = document.getElementById("page");
  const scroll = main.scrollTop;
  main.replaceChildren(
    el("h1", null, t(TITLES[page])),
    transient.error && el("div", { class: "banner error", role: "alert" }, icon("error"), el("div", { class: "banner-text" }, transient.error),
      el("button", { class: "icon-button", title: t("close"), "aria-label": t("close"), onclick: () => { transient.error = ""; render(); } }, icon("close"))),
    ...pages[page]().flat(Infinity).filter(Boolean));
  main.scrollTop = scroll;
  restoreFocus(mark);
}

async function boot() {
  state = await invoke("load_state");
  invoke("set_window_theme", { theme: state.config.theme });
  matchMedia("(prefers-color-scheme: dark)").addEventListener("change", render);
  narrow.addEventListener("change", render);
  window.addEventListener("focus", refreshAgent);
  render();
}

boot();
