// Settings window logic: plain DOM, no framework. Every change is saved at once.
"use strict";

const invoke = window.__TAURI__.core.invoke;
const ICONS = { general: "\uE713", activation: "\uE765", characters: "\uE8D2", bar: "\uE90E", games: "\uE7FC", about: "\uE946", warning: "\uE7BA", remove: "\uE74D", open: "\uE8A7" };
const PAGES = ["general", "activation", "characters", "bar", "games", "about"];
const POSITIONS = [
  ["top-left", "tl"], ["top-center", "tc"], ["top-right", "tr"],
  ["left", "ml"], ["center", "mc"], ["right", "mr"],
  ["bottom-left", "bl"], ["bottom-center", "bc"], ["bottom-right", "br"],
];

let state = null;
let page = "general";
let saveTimer = 0;
let transient = { picker: null, importMessage: "", customKey: "a" };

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
  for (const child of children.flat()) {
    if (child != null && child !== false) node.append(child);
  }
  return node;
}
const icon = name => el("span", { class: "icon", "aria-hidden": "true" }, ICONS[name]);

function applyTheme() {
  const choice = state.config.theme;
  const dark = choice === "dark" || (choice === "auto" && matchMedia("(prefers-color-scheme: dark)").matches);
  const root = document.documentElement;
  root.dataset.theme = dark ? "dark" : "light";
  root.lang = lang();
  root.style.setProperty("--accent", state.accent);
  const [r, g, b] = [1, 3, 5].map(i => parseInt(state.accent.slice(i, i + 2), 16));
  root.style.setProperty("--on-accent", 0.299 * r + 0.587 * g + 0.114 * b > 150 ? "#000" : "#fff");
}

function save() {
  clearTimeout(saveTimer);
  saveTimer = setTimeout(async () => {
    try {
      state.config = await invoke("save_config", { config: state.config });
    } catch (error) {
      alert(t("saveError") + error);
    }
  }, 150);
}

function change(patch, rerender = true) {
  Object.assign(state.config, patch);
  save();
  if ("theme" in patch) {
    invoke("set_window_theme", { theme: state.config.theme });
  }
  if (rerender) render();
}

// ---- Building blocks -------------------------------------------------------

function card(title, desc, control, options = {}) {
  return el("div", { class: "card" + (options.sub ? " sub" : "") + (options.disabled ? " disabled" : "") },
    options.icon && icon(options.icon),
    el("div", { class: "card-text" }, el("div", { class: "card-title" }, title), desc && el("div", { class: "card-desc" }, desc)),
    el("div", { class: "card-control" }, control));
}

function toggle(checked, onchange, label) {
  return [
    el("span", { class: "switch-label", "aria-hidden": "true" }, checked ? t("on") : t("off")),
    el("label", { class: "switch" },
      el("input", { type: "checkbox", role: "switch", checked, "aria-label": label, onchange: e => onchange(e.target.checked) }),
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
  const value = el("span", { class: "range-value" }, state.config[key] + " ms");
  const input = el("input", {
    type: "range", min, max, step: 10, value: state.config[key], "aria-label": label,
    oninput: e => { value.textContent = e.target.value + " ms"; },
    onchange: e => change({ [key]: Number(e.target.value) }, false),
  });
  return [input, value];
}

function addRow(key, placeholder, extra) {
  const items = state.config[key];
  const input = el("input", { type: "text", placeholder, "aria-label": placeholder, spellcheck: false });
  const add = () => {
    const value = input.value.trim();
    if (value && !items.some(i => i.toLowerCase() === value.toLowerCase())) change({ [key]: [...items, value] });
    input.value = "";
  };
  input.addEventListener("keydown", e => { if (e.key === "Enter") add(); });
  return el("div", { class: "add" }, input, el("button", { class: "button", onclick: add }, t("add")), extra);
}

function itemRows(key, emptyText) {
  const items = state.config[key];
  if (!items.length) return el("div", { class: "empty" }, emptyText);
  return el("div", { class: "row-list" }, items.map(item => el("div", { class: "row" },
    el("span", { class: "grow" }, item),
    el("button", { class: "icon-button", title: t("remove"), "aria-label": `${t("remove")} ${item}`, onclick: () => change({ [key]: items.filter(i => i !== item) }) }, icon("remove")))));
}

const keyLabel = name => (name.length === 1 ? name.toUpperCase() : t("keyNames")[name] || name);

// ---- Pages -----------------------------------------------------------------

const pages = {
  general() {
    return [
      !state.agentRunning && el("div", { class: "banner", role: "status" }, icon("warning"),
        el("div", { class: "banner-text" }, state.agentFound ? t("notRunning") : t("agentMissing")),
        state.agentFound && el("button", { class: "button accent", onclick: startAgent }, t("start"))),
      state.powertoysActive && el("div", { class: "banner", role: "status" }, icon("warning"), el("div", { class: "banner-text" }, t("ptConflict"))),
      el("div", { class: "group" },
        toggleCard("enabled", "enabled", t("enabledDesc"), { icon: "activation" }),
        card(t("startup"), t("startupDesc"), toggle(state.startup, setStartup, t("startup")), { disabled: !state.agentFound }),
        card(t("language"), t("languageDesc"), select(state.config.language,
          [["auto", t("langAuto")], ["es", "Español"], ["en", "English"]], v => change({ language: v }), t("language"))),
        card(t("theme"), t("themeDesc"), select(state.config.theme,
          [["auto", t("themeAuto")], ["light", t("themeLight")], ["dark", t("themeDark")]], v => change({ theme: v }), t("theme")))),
    ];
  },

  activation() {
    const hold = state.config.trigger === "hold";
    const triggerKey = { space: t("trSpace"), arrows: "→", both: t("trSpace") }[state.config.trigger];
    return [
      el("div", { class: "group" },
        card(t("trigger"), t("triggerDesc"), select(state.config.trigger,
          [["space", t("trSpace")], ["arrows", t("trArrows")], ["both", t("trBoth")], ["hold", t("trHold")]], v => change({ trigger: v }), t("trigger"))),
        hold
          ? card(t("holdDelay"), t("holdDelayDesc"), slider("holdDelayMs", 200, 2000, t("holdDelay")))
          : card(t("inputDelay"), t("inputDelayDesc"), slider("inputDelayMs", 100, 1000, t("inputDelay")))),
      el("h2", null, t("howTitle")),
      el("div", { class: "card block" }, el("ol", { class: "steps" },
        el("li", null, t("how1"), " ", el("kbd", null, "N"), "."),
        hold ? el("li", null, t("how2hold")) : el("li", null, t("how2"), " ", el("kbd", null, triggerKey), "."),
        el("li", null, t("how3"), " ", el("kbd", null, t("trSpace")), " ", t("how3b")),
        el("li", null, t("how4")),
        el("li", null, el("kbd", null, "Esc"), " ", t("how5")))),
    ];
  },

  characters() {
    const active = state.config.sets;
    const ordered = [...active.map(id => state.sets.find(s => s.id === id)).filter(Boolean), ...state.sets.filter(s => !active.includes(s.id))];
    const custom = Object.entries(state.config.custom);
    const input = el("input", { type: "text", placeholder: t("addChars"), "aria-label": t("addChars"), spellcheck: false });
    const addCustom = () => {
      const chars = input.value.split(/\s+/).filter(Boolean);
      if (!chars.length) return;
      const key = transient.customKey;
      const current = state.config.custom[key] || [];
      change({ custom: { ...state.config.custom, [key]: [...new Set([...current, ...chars])] } });
    };
    input.addEventListener("keydown", e => { if (e.key === "Enter") addCustom(); });
    const removeCustom = (key, ch) => {
      const next = { ...state.config.custom, [key]: state.config.custom[key].filter(c => c !== ch) };
      if (!next[key].length) delete next[key];
      change({ custom: next });
    };
    return [
      el("p", { class: "lead" }, t("setsLead")),
      el("div", { class: "group" }, ordered.map(set => {
        const on = active.includes(set.id);
        const preview = [...new Set(set.entries.flatMap(([, chars]) => chars))];
        return card(lang() === "es" ? set.nameEs : set.nameEn, el("div", { class: "preview", "aria-hidden": "true" }, preview.map(c => el("span", null, c))),
          toggle(on, v => change({ sets: v ? [...active, set.id] : active.filter(id => id !== set.id) }), lang() === "es" ? set.nameEs : set.nameEn));
      })),
      el("h2", null, t("customTitle")),
      el("div", { class: "card block" },
        el("div", { class: "card-desc" }, t("customLead")),
        el("div", { class: "add" },
          select(transient.customKey, state.keyNames.map(k => [k, keyLabel(k)]), v => { transient.customKey = v; }, t("key")),
          input, el("button", { class: "button", onclick: addCustom }, t("add"))),
        custom.length
          ? el("div", { class: "row-list" }, custom.map(([key, chars]) => el("div", { class: "row" },
              el("span", { class: "key" }, keyLabel(key)),
              el("div", { class: "chips grow" }, chars.map(c => el("span", { class: "chip small" }, c,
                el("button", { "aria-label": `${t("remove")} ${c}`, onclick: () => removeCustom(key, c) }, "✕")))))))
          : el("div", { class: "empty" }, t("noCustom"))),
    ];
  },

  bar() {
    return [
      el("div", { class: "group" },
        card(t("position"), t("positionDesc"), el("div", { class: "screen", role: "group", "aria-label": t("position") },
          POSITIONS.map(([id, cls]) => el("button", {
            class: cls, "aria-label": id, "aria-pressed": String(state.config.position === id), onclick: () => change({ position: id }),
          })))),
        toggleCard("sortByUsage", "sortUsage", t("sortUsageDesc")),
        toggleCard("startFromLeft", "fromLeft", t("fromLeftDesc")),
        toggleCard("showDescription", "describe", t("describeDesc"))),
    ];
  },

  games() {
    const off = !state.config.gameMode;
    const pickerButton = el("button", { class: "button", onclick: togglePicker }, t("pickOpen"));
    return [
      el("div", { class: "group" },
        toggleCard("gameMode", "gameMode", t("gameModeDesc"), { icon: "games" }),
        toggleCard("detectWindowsGames", "winGames", t("winGamesDesc")(state.gamesKnown), { sub: true, disabled: off }),
        toggleCard("detectGameFolders", "folders", t("foldersDesc"), { sub: true, disabled: off }),
        toggleCard("detectFullscreen", "fullscreen", t("fullscreenDesc"), { sub: true, disabled: off })),
      el("h2", null, t("excluded"), state.config.excludedApps.length ? el("span", { class: "count" }, String(state.config.excludedApps.length)) : null),
      el("div", { class: "card block" },
        el("div", { class: "card-desc" }, t("excludedLead")),
        addRow("excludedApps", t("exeName"), pickerButton),
        transient.picker && el("div", { class: "picker" }, transient.picker.length
          ? transient.picker.map(app => el("button", { onclick: () => pickApp(app.exe) }, el("span", { class: "mono" }, app.exe), el("small", null, app.title)))
          : el("div", { class: "empty", style: "padding:10px" }, t("noApps"))),
        itemRows("excludedApps", t("noExcluded"))),
      el("h2", null, t("ownFolders")),
      el("div", { class: "card block" + (off || !state.config.detectGameFolders ? " disabled" : "") },
        el("div", { class: "card-desc" }, t("ownFoldersLead")),
        addRow("gameFolders", t("folderPath")), itemRows("gameFolders", t("noFolders"))),
    ];
  },

  about() {
    return [
      el("div", { class: "group" },
        card("Enye", `${t("version")} ${state.version}`, null, { icon: "about" }),
        card(t("guide"), t("guideDesc"), el("button", { class: "button", onclick: () => invoke("open_guide") }, t("open"))),
        state.powertoysFound && card(t("importTitle"), transient.importMessage || t("importDesc"),
          el("button", { class: "button", onclick: importPowerToys }, t("importButton"))),
        card(state.portable ? t("portableFolder") : t("configFolder"),
          el("div", null, el("span", { class: "mono" }, state.configDir), state.portable && el("div", null, t("portableDesc"))), null)),
      el("h2", null, t("privacyTitle")),
      el("div", { class: "card block" }, el("div", { class: "card-desc" }, t("privacy"))),
    ];
  },
};

// ---- Actions ---------------------------------------------------------------

async function setStartup(enabled) {
  await invoke("set_startup", { enabled });
  state.startup = (await invoke("load_state")).startup;
  render();
}

async function startAgent() {
  await invoke("start_agent");
  setTimeout(refreshAgent, 600);
}

async function refreshAgent() {
  const running = await invoke("agent_running");
  if (running !== state.agentRunning) {
    state.agentRunning = running;
    render();
  }
}

async function togglePicker() {
  transient.picker = transient.picker ? null : await invoke("running_apps");
  render();
}

function pickApp(exe) {
  transient.picker = null;
  const items = state.config.excludedApps;
  if (items.some(i => i.toLowerCase() === exe.toLowerCase())) render();
  else change({ excludedApps: [...items, exe] });
}

async function importPowerToys() {
  try {
    const result = await invoke("import_powertoys");
    state.config = result.config;
    transient.importMessage = t("importDone") + (result.skippedSets.length ? " " + t("importSkipped") + result.skippedSets.join(", ") + "." : "");
    invoke("set_window_theme", { theme: state.config.theme });
  } catch (error) {
    transient.importMessage = error === "not-found" ? t("importMissing") : String(error);
  }
  render();
}

// ---- Rendering -------------------------------------------------------------

function render() {
  applyTheme();
  const titles = { general: "navGeneral", activation: "navActivation", characters: "navCharacters", bar: "navBar", games: "navGames", about: "navAbout" };
  const nav = document.getElementById("nav");
  nav.replaceChildren(
    el("div", { class: "brand" },
      el("div", { class: "brand-mark", "aria-hidden": "true" }, "ñ"),
      el("div", { class: "brand-text" },
        el("div", { class: "brand-name" }, "Enye"),
        el("div", { class: "brand-state" }, el("span", { class: "dot" + (state.agentRunning ? " on" : "") }), state.agentRunning ? t("running") : t("stopped")))),
    ...PAGES.slice(0, 5).map(navItem), el("div", { class: "nav-spacer" }), navItem("about"));
  function navItem(id) {
    return el("button", { class: "nav-item", "aria-current": id === page ? "page" : null, onclick: () => { page = id; transient.picker = null; render(); main.scrollTop = 0; } },
      icon(id), el("span", null, t(titles[id])));
  }
  const main = document.getElementById("page");
  const scroll = main.scrollTop;
  main.replaceChildren(el("h1", null, t(titles[page])), ...pages[page]().flat().filter(Boolean));
  main.scrollTop = scroll;
}

async function boot() {
  state = await invoke("load_state");
  invoke("set_window_theme", { theme: state.config.theme });
  matchMedia("(prefers-color-scheme: dark)").addEventListener("change", render);
  window.addEventListener("focus", refreshAgent);
  render();
}

boot();
