// The page of a user: games, devices and account.
"use strict";

const TEXTS = {
  en: {
    tagline: "Your Nintendo DS saves, on every device",
    user: "User name", password: "Password", invite: "Invitation code",
    login: "Sign in", signup: "Create an account", have_account: "I already have an account",
    signup_closed: "New accounts are made by whoever runs this server.",
    password_hint: "Password, at least 8 characters",
    games: "Games", devices: "Devices", account: "Account", logout: "Sign out",
    of: "{} of {}",
    no_games: "No saves yet. Add a device, and play.",
    search: "Search", no_match: "No game matches.",
    no_devices: "No devices yet. Each one gets a token of its own.",
    versions: ["1 version", "{} versions"], deleted: "Deleted", slot: "Slot {}",
    rename: "Rename", slot_name: "Name of this save slot", save: "Save",
    renamed: "Renamed. Devices get the name the next time they synchronize.",
    current: "Current", from: "from {}", restore: "Restore", download: "Download",
    restore_ask: "Bring this version back to every device?",
    restored: "The version is current again. Devices get it the next time they synchronize.",
    delete_save: "Delete from the cloud", delete_save_ask: "Delete all the versions of this save from the cloud? Devices keep theirs, and send it again if it is played or synchronized there.",
    add_console: "Add a Nintendo 3DS", add_computer: "Add a computer",
    device_name: "Name of the device", create: "Create the token", computer: "Computer",
    revoke: "Remove", revoke_ask: "Remove {}? Its token stops working at once. The saves stay.",
    never: "Never used", used: "Used {}",
    scan_1: "Open Conchiglia on the console and press X for the settings.",
    scan_2: "Choose “Shared saves”, then “Scan the QR code”.",
    scan_3: "Point the outer camera at this code.",
    paste_1: "On the computer, open the settings of Conchiglia and turn on the shared saves.",
    paste_2: "Paste this connection code.",
    once: "The token is only shown now. If you lose it, remove the device and add it again.",
    by_hand: "To type it instead", code: "Connection code", server: "Server", token: "Token",
    copy: "Copy", copied: "Copied", done: "Done", cancel: "Cancel", close: "Close",
    no_console: "A Nintendo 3DS cannot reach the address of this page: it needs one that begins with http:// and is not localhost. Open the page with such an address, or set CONCHIGLIA_CLOUD_CONSOLE_URL on the server.",
    since: "Here since {}", usage: "Usage", access: "Access", deletion: "Deletion",
    password_about: "After a change, other browsers have to sign in again. Devices go on as before.",
    change_password: "Change the password", current_password: "Current password",
    new_password: "New password, at least 8 characters", change: "Change",
    password_changed: "Password changed. Other browsers have to sign in again.",
    delete_account: "Delete the account", delete_account_ask: "This deletes your account and all the saves on this server, for good. Those on your devices stay.",
    delete: "Delete", now: "just now",
    cheats: "Cheats", cheats_database: "Cheat database", cheats_own: "Yours", cheats_shared: "That of the server",
    cheats_games: ["1 game", "{} games"], cheats_none: "None. Upload one to use cheats on your Nintendo 3DS.",
    cheats_about: "A file usrcheat.dat of up to {}. Your devices take the cheats of their games from it, instead of from that of the server.",
    file: "File", upload: "Upload", uploading: "Uploading the database…", cheats_sent: "Database uploaded.", cheats_remove: "Remove mine",
    e_name: "The user name can have up to 32 characters among a-z, 0-9, - and _.",
    e_password: "The password needs at least 8 characters.",
    e_current: "The password is wrong.",
    e_taken: "That name is taken.", e_credentials: "The name or the password is wrong.",
    e_invite: "The invitation code is wrong.", e_closed: "This server takes no new accounts.",
    e_slow: "Too many attempts. Try again in ten minutes.",
    e_device_name: "Give the device a name.", e_devices: "You have as many devices as allowed. Remove one first.",
    e_address: "The server does not know its own address.",
    e_cheats: "This file is not a usrcheat.dat database.", e_cheats_large: "The file is too large.",
    e_signed_out: "Sign in again.", e_not_found: "It is no longer there.",
    e_failed: "Something went wrong on the server.", e_offline: "The server does not answer.",
  },
  it: {
    tagline: "I tuoi salvataggi Nintendo DS, su ogni dispositivo",
    user: "Nome utente", password: "Password", invite: "Codice d'invito",
    login: "Accedi", signup: "Crea un account", have_account: "Ho già un account",
    signup_closed: "I nuovi account li crea chi gestisce questo server.",
    password_hint: "Password, almeno 8 caratteri",
    games: "Giochi", devices: "Dispositivi", account: "Account", logout: "Esci",
    of: "{} di {}",
    no_games: "Ancora nessun salvataggio. Aggiungi un dispositivo e gioca.",
    search: "Cerca", no_match: "Nessun gioco corrisponde.",
    no_devices: "Ancora nessun dispositivo. Ognuno riceve un token tutto suo.",
    versions: ["1 versione", "{} versioni"], deleted: "Eliminato", slot: "Slot {}",
    rename: "Rinomina", slot_name: "Nome di questo slot", save: "Salva",
    renamed: "Rinominato. I dispositivi riceveranno il nome alla prossima sincronizzazione.",
    current: "Attuale", from: "da {}", restore: "Ripristina", download: "Scarica",
    restore_ask: "Riportare questa versione su tutti i dispositivi?",
    restored: "La versione è di nuovo quella attuale. I dispositivi la riceveranno alla prossima sincronizzazione.",
    delete_save: "Elimina dal cloud", delete_save_ask: "Eliminare dal cloud tutte le versioni di questo salvataggio? I dispositivi tengono il loro, e lo inviano di nuovo se lì viene giocato o sincronizzato.",
    add_console: "Aggiungi un Nintendo 3DS", add_computer: "Aggiungi un computer",
    device_name: "Nome del dispositivo", create: "Crea il token", computer: "Computer",
    revoke: "Rimuovi", revoke_ask: "Rimuovere {}? Il suo token smette subito di funzionare. I salvataggi restano.",
    never: "Mai usato", used: "Usato {}",
    scan_1: "Apri Conchiglia sulla console e premi X per le impostazioni.",
    scan_2: "Scegli «Salvataggi condivisi», poi «Scansiona il codice QR».",
    scan_3: "Inquadra questo codice con la fotocamera esterna.",
    paste_1: "Sul computer, apri le impostazioni di Conchiglia e attiva i salvataggi condivisi.",
    paste_2: "Incolla questo codice di connessione.",
    once: "Il token si vede solo ora. Se lo perdi, rimuovi il dispositivo e aggiungilo di nuovo.",
    by_hand: "Per inserirlo a mano", code: "Codice di connessione", server: "Server", token: "Token",
    copy: "Copia", copied: "Copiato", done: "Fatto", cancel: "Annulla", close: "Chiudi",
    no_console: "Un Nintendo 3DS non può raggiungere l'indirizzo di questa pagina: ne serve uno che inizi con http:// e non sia localhost. Apri la pagina con un indirizzo del genere, o imposta CONCHIGLIA_CLOUD_CONSOLE_URL sul server.",
    since: "Qui dal {}", usage: "Utilizzo", access: "Accesso", deletion: "Eliminazione",
    password_about: "Se la cambi, gli altri browser devono accedere di nuovo. I dispositivi continuano come prima.",
    change_password: "Cambia la password", current_password: "Password attuale",
    new_password: "Nuova password, almeno 8 caratteri", change: "Cambia",
    password_changed: "Password cambiata. Gli altri browser devono accedere di nuovo.",
    delete_account: "Elimina l'account", delete_account_ask: "Elimina per sempre il tuo account e tutti i salvataggi su questo server. Quelli sui tuoi dispositivi restano.",
    delete: "Elimina", now: "proprio ora",
    cheats: "Trucchi", cheats_database: "Database dei trucchi", cheats_own: "Il tuo", cheats_shared: "Quello del server",
    cheats_games: ["1 gioco", "{} giochi"], cheats_none: "Nessuno. Caricane uno per usare i trucchi sul tuo Nintendo 3DS.",
    cheats_about: "Un file usrcheat.dat fino a {}. I tuoi dispositivi prendono da lì i trucchi dei loro giochi, invece che da quello del server.",
    file: "File", upload: "Carica", uploading: "Carico il database…", cheats_sent: "Database caricato.", cheats_remove: "Rimuovi il mio",
    e_name: "Il nome utente può avere fino a 32 caratteri tra a-z, 0-9, - e _.",
    e_password: "La password deve avere almeno 8 caratteri.",
    e_current: "La password è sbagliata.",
    e_taken: "Quel nome è già preso.", e_credentials: "Il nome o la password è sbagliato.",
    e_invite: "Il codice d'invito è sbagliato.", e_closed: "Questo server non accetta nuovi account.",
    e_slow: "Troppi tentativi. Riprova tra dieci minuti.",
    e_device_name: "Dai un nome al dispositivo.", e_devices: "Hai già il numero massimo di dispositivi. Prima rimuovine uno.",
    e_address: "Il server non conosce il proprio indirizzo.",
    e_cheats: "Questo file non è un database usrcheat.dat.", e_cheats_large: "Il file è troppo grande.",
    e_signed_out: "Accedi di nuovo.", e_not_found: "Non c'è più.",
    e_failed: "Qualcosa è andato storto sul server.", e_offline: "Il server non risponde.",
  },
};

const LANGUAGE = navigator.language.startsWith("it") ? "it" : "en";
const T = TEXTS[LANGUAGE];
document.documentElement.lang = LANGUAGE;

const app = document.getElementById("app");
const dialog = document.getElementById("dialog");
const toast = document.getElementById("toast");

let profile = null;
let tab = "games";
/** What is being searched among the games. */
let query = "";

const fill = (text, ...values) => values.reduce((t, v) => t.replace("{}", v), text);
const count = ([one, many], n) => (n === 1 ? one : fill(many, n));
const problem = (code) => T["e_" + code] || T.e_failed;

/** Makes an element. Text always goes in as text, never as HTML. */
function el(name, options = {}, ...children) {
  const [tag, ...classes] = name.split(".");
  const node = document.createElement(tag);
  node.className = classes.join(" ");
  for (const [key, value] of Object.entries(options)) {
    if (key.startsWith("on")) node.addEventListener(key.slice(2), value);
    else if (value === true) node.setAttribute(key, "");
    else if (value !== false && value != null) node.setAttribute(key, value);
  }
  node.append(...children.flat().filter((c) => c != null));
  return node;
}

function drawing(size, shapes, title) {
  const make = (tag, attributes) => {
    const node = document.createElementNS("http://www.w3.org/2000/svg", tag);
    for (const [key, value] of Object.entries(attributes)) node.setAttribute(key, value);
    return node;
  };
  const accessible = title ? { role: "img", "aria-label": title } : { "aria-hidden": "true" };
  const svg = make("svg", { viewBox: `0 0 ${size} ${size}`, ...accessible });
  svg.append(...shapes.map(([tag, attributes]) => make(tag, attributes)));
  return svg;
}

/** `body` is a file, or what becomes JSON. */
async function ask(method, path, body) {
  const isFile = body instanceof Blob;
  let response;
  try {
    response = await fetch("api/" + path, {
      method,
      headers: { "x-conchiglia-page": "1", ...(body && !isFile && { "content-type": "application/json" }) },
      body: isFile ? body : body && JSON.stringify(body),
    });
  } catch {
    throw new Error(T.e_offline);
  }
  const answer = await response.json().catch(() => ({ error: "failed" }));
  if (response.ok) return answer;
  if (answer.error === "signed_out") {
    dialog.close();
    await load();
  }
  // Whoever is signed in was not asked for the name.
  const signedIn = answer.error === "credentials" && path !== "login";
  throw new Error(problem(signedIn ? "current" : answer.error));
}

let hiding;
function say(text) {
  toast.textContent = text;
  toast.classList.add("shown");
  clearTimeout(hiding);
  hiding = setTimeout(() => toast.classList.remove("shown"), 4500);
}

const relative = new Intl.RelativeTimeFormat(LANGUAGE, { numeric: "auto" });
/** By the clock of the server, since that made the times. */
function ago(time) {
  const seconds = Math.max(0, profile.now - time);
  for (const [unit, length] of [["year", 31557600], ["month", 2629800], ["day", 86400], ["hour", 3600], ["minute", 60]]) {
    if (seconds >= length) return relative.format(-Math.floor(seconds / length), unit);
  }
  return T.now;
}
const exact = (time) => new Date(time * 1000).toLocaleString(LANGUAGE);
const bytes = (n) => (n < 1048576 ? `${Math.ceil(n / 1024)} KB` : `${+(n / 1048576).toFixed(1)} MB`);

const button = (text, action, kind = "") =>
  el("button.button" + kind, { type: "button", onclick: action }, text);

function field(label, name, options = {}) {
  return el("label", {}, label, el("input", { name, required: true, ...options }));
}

/** A form that shows what went wrong, and cannot be sent twice at once. */
function form(submit, submitText, fields, extra = [], kind = ".primary") {
  const trouble = el("p.problem", { role: "alert" });
  const send = el("button.button" + kind, {}, submitText);
  return el("form", {
    onsubmit: async (event) => {
      event.preventDefault();
      const values = Object.fromEntries(new FormData(event.target));
      trouble.textContent = "";
      send.disabled = true;
      try {
        await submit(values, event.target);
      } catch (error) {
        trouble.textContent = error.message;
      }
      send.disabled = false;
    },
  }, fields, trouble, el("div.actions", {}, extra, send));
}

function open(title, ...content) {
  dialog.replaceChildren(el("div.stack", {}, el("h2", { id: "title" }, title), ...content));
  dialog.setAttribute("aria-labelledby", "title");
  if (!dialog.open) dialog.showModal();
}
const cancel = (text = T.cancel) => button(text, () => dialog.close());

function confirm(title, text, actionText, action) {
  const run = async () => {
    await action();
    dialog.close();
    await load();
  };
  open(title, el("p", {}, text), form(run, actionText, [], [cancel()], ".danger"));
}

// Without an account

function showWelcome(signingUp) {
  query = "";
  const header = el("header", {}, el("img", { src: "icon.svg", alt: "" }),
    el("h1", {}, "Conchiglia Cloud"), el("p.muted", {}, T.tagline));
  const user = field(T.user, "user", { autocomplete: "username", autocapitalize: "none", spellcheck: "false", maxlength: 32, autofocus: true });
  const enter = (path) => async (values) => {
    await ask("POST", path, values);
    tab = path === "signup" ? "devices" : "games";
    await load();
  };
  const content = signingUp
    ? form(enter("signup"), T.signup, [
        field(T.invite, "invite", { autocomplete: "off" }), user,
        field(T.password_hint, "password", { type: "password", autocomplete: "new-password", minlength: 8 }),
      ], [button(T.have_account, () => showWelcome(false))])
    : form(enter("login"), T.login, [
        user, field(T.password, "password", { type: "password", autocomplete: "current-password" }),
      ], profile.signup ? [button(T.signup, () => showWelcome(true))] : []);
  const closed = profile.signup ? null : el("p.muted.small", {}, T.signup_closed);
  app.replaceChildren(el("div.welcome", {}, el("section.glass.stack", {}, header, content, closed)));
}

// Games

/** The initial of a text, always in the same color for the same `seed`, as with the icons of Conchiglia. */
function letter(text, seed) {
  let hue = 0;
  for (const c of seed) hue = (hue * 31 + c.codePointAt(0)) % 360;
  const node = el("span.letter", { "aria-hidden": "true" }, [...text][0].toUpperCase());
  node.style.background = `linear-gradient(140deg, hsl(${hue} 65% 58%), hsl(${hue + 40} 60% 42%))`;
  return node;
}

/** Those that the server could not find, so as not to ask again. */
const missing = new Set();

/** The cover of the game. Its letter is there until that arrives, or if there is none. */
function picture(game) {
  const node = el("span.picture", {}, letter(name(game), game.key.split(":")[1].slice(0, 4)));
  const code = /^nds:([A-Z0-9]{4})-/.exec(game.key)?.[1];
  if (!profile.covers || !code || missing.has(code)) return node;
  const cover = el("img", {
    src: `api/covers/${code}`, alt: "", loading: "lazy",
    onload: () => node.replaceChildren(cover),
    onerror: () => { missing.add(code); cover.remove(); },
  });
  node.append(cover);
  return node;
}

/** With the name of the save slot. All but the first have a number after a dot. */
function name(game) {
  const number = game.key.split(".")[1];
  const slot = game.name || (number && fill(T.slot, number));
  return (game.title || game.key) + (slot ? ` · ${slot}` : "");
}

function drawGames() {
  const last = (game) => game.revisions[0];
  const games = profile.games.sort((a, b) => last(a).deleted - last(b).deleted || last(b).modified - last(a).modified);
  const tile = (game) => el("button.tile" + (last(game).deleted ? ".deleted" : ""), { type: "button", onclick: () => showGame(game) },
    picture(game), el("span.title", {}, name(game)),
    el("span.muted.small", {}, last(game).deleted ? T.deleted : ago(last(game).modified)));
  if (!games.length) return { content: el("p.muted", {}, T.no_games) };

  const tiles = games.map((game) => [tile(game), searchable(`${name(game)} ${game.key.split(":")[1]}`)]);
  const nothing = el("p.muted", { role: "status" });
  // Hidden rather than drawn again, or the covers would flash at every letter.
  const search = () => {
    const words = searchable(query).split(/\s+/);
    for (const [node, text] of tiles) node.hidden = !words.every((word) => text.includes(word));
    nothing.textContent = tiles.every(([node]) => node.hidden) ? T.no_match : "";
  };
  const input = el("input.search", {
    type: "search", value: query, placeholder: T.search, "aria-label": T.search, autocomplete: "off", spellcheck: "false",
    oninput: () => { query = input.value; search(); },
  });
  search();
  return { tool: input, content: [el("div.grid", {}, tiles.map(([node]) => node)), nothing] };
}

/** Lowercase without accents. */
const searchable = (text) => text.normalize("NFD").replace(/\p{M}/gu, "").toLowerCase();

function showGame(game) {
  const path = `saves/${encodeURIComponent(game.key)}`;
  const deleted = game.revisions[0].deleted;
  const row = (r, index) => el("li.row", {},
    el("span.dot" + (index || deleted ? "" : ".good")),
    el("div.grow", {},
      el("p", { title: exact(r.modified) }, ago(r.modified), r.deleted ? ` · ${T.deleted}` : index ? "" : ` · ${T.current}`),
      el("p.muted.small", {}, [r.device && fill(T.from, r.device), r.size && bytes(r.size)].filter(Boolean).join(" · "))),
    index && !r.deleted ? button(T.restore, () => confirm(name(game), T.restore_ask, T.restore, async () => {
      await ask("POST", `${path}/${r.revision}`);
      say(T.restored);
    })) : null,
    r.deleted ? null : el("a.button", { href: `api/${path}/${r.revision}`, download: true }, T.download));
  open(name(game),
    el("div.about", {}, picture(game),
      el("p.muted.small", {}, game.key, el("br"), count(T.versions, game.revisions.length))),
    el("ul.rows", {}, game.revisions.map(row)),
    el("div.actions", {},
      button(T.delete_save, () => confirm(name(game), T.delete_save_ask, T.delete_save, () => ask("DELETE", path)), ".danger"),
      deleted ? null : button(T.rename, () => renameGame(game, path)),
      cancel(T.close)));
}

function renameGame(game, path) {
  open(name(game), form(async (values) => {
    await ask("PUT", path, values);
    dialog.close();
    say(T.renamed);
    await load();
  }, T.save, [field(T.slot_name, "name", { value: game.name, maxlength: 40, required: false, autocomplete: "off", autofocus: true })], [cancel()]));
}

// Devices

function drawDevices() {
  const row = (device) => el("li.row", {},
    el("span.dot" + (device.seen ? ".good" : "")),
    el("div.grow", {}, el("p.cut", {}, device.name),
      el("p.muted.small", {}, device.seen ? fill(T.used, ago(device.seen)) : T.never)),
    button(T.revoke, () => confirm(device.name, fill(T.revoke_ask, device.name), T.revoke,
      () => ask("DELETE", `devices/${device.id}`)), ".danger"));
  const content = el("div.stack", {},
    profile.devices.length ? el("ul.rows", {}, profile.devices.map(row)) : el("p.muted", {}, T.no_devices),
    el("div.actions", {},
      button(T.add_computer, () => nameDevice(false)),
      button(T.add_console, () => nameDevice(true), ".primary")));
  return { content };
}

function nameDevice(console) {
  const title = console ? T.add_console : T.add_computer;
  if (console && !profile.console) return open(title, el("p.problem", {}, T.no_console), el("div.actions", {}, cancel(T.close)));
  const value = console ? "Nintendo 3DS" : T.computer;
  open(title, form(async (values) => {
    const device = await ask("POST", "devices", { name: values.name, console });
    showDevice(device, console);
    await load();
  }, T.create, [field(T.device_name, "name", { value, maxlength: 40, autocomplete: "off" })], [cancel()]));
}

function copyable(label, value) {
  const input = el("input", { value, readonly: true, onfocus: () => input.select() });
  const copy = async () => {
    input.select();
    // The clipboard needs HTTPS. The old way does not.
    const copied = navigator.clipboard
      ? await navigator.clipboard.writeText(value).then(() => true, () => false)
      : document.execCommand("copy");
    if (copied) say(T.copied);
  };
  return el("label", {}, label, el("div.copy", {}, input, button(T.copy, copy)));
}

function drawQr(rows) {
  // The empty border is part of the code.
  const size = rows.length + 8;
  const path = rows.map((row, y) => [...row].map((dot, x) => (dot === "1" ? `M${x + 4} ${y + 4}h1v1h-1z` : "")).join("")).join("");
  const svg = drawing(size, [["rect", { width: size, height: size, fill: "#fff" }], ["path", { d: path, fill: "#000", "shape-rendering": "crispEdges" }]], "QR");
  svg.classList.add("qr");
  return svg;
}

function showDevice(device, console) {
  const steps = console ? [T.scan_1, T.scan_2, T.scan_3] : [T.paste_1, T.paste_2];
  const by_hand = el("details", {}, el("summary", {}, T.by_hand), el("div.stack", {},
    copyable(T.server, device.server), copyable(T.user, device.user), copyable(T.token, device.token)));
  open(device.name, el("ol", {}, steps.map((s) => el("li", {}, s))),
    console && device.qr ? drawQr(device.qr) : copyable(T.code, device.code),
    by_hand, el("p.small.problem", {}, T.once),
    el("div.actions", {}, button(T.done, () => dialog.close(), ".primary")));
}

// Account

const secret = (label, name, autocomplete, minlength) =>
  field(label, name, { type: "password", autocomplete, minlength });

function drawAccount() {
  const since = new Date(profile.created * 1000).toLocaleDateString(LANGUAGE, { dateStyle: "long" });
  const signOut = async () => {
    await ask("POST", "logout").catch((error) => say(error.message));
    await load();
  };
  const row = (title, about, action) => el("li.row", {},
    el("div.grow", {}, el("p", {}, title), el("p.muted.small", {}, about)), action);
  const section = (title, ...content) => el("section.part", {}, el("h3", {}, title), ...content);
  const content = el("div.profile", {},
    el("div.who", {}, letter(profile.user, profile.user), el("h3.cut", {}, profile.user),
      el("p.muted.small", {}, fill(T.since, since)), button(T.logout, signOut)),
    el("div.stack", {},
      section(T.usage, el("div.meters", {}, ["games", "devices"].map(meter))),
      section(T.cheats, el("ul.rows", {}, row(T.cheats_database, aboutCheats(), button(profile.cheats ? T.change : T.upload, changeCheats)))),
      section(T.access, el("ul.rows", {}, row(T.password, T.password_about, button(T.change, changePassword)))),
      section(T.deletion, el("ul.rows", {}, row(T.delete_account, T.delete_account_ask, button(T.delete, deleteAccount, ".danger"))))));
  return { content };
}

/** How much of what is allowed is taken, on the way to where it is. */
function meter(id) {
  const [taken, most] = usage(id);
  const part = el("span", { hidden: !taken });
  part.style.width = `${Math.min(1, taken / most) * 100}%`;
  return el("button.row.meter", { type: "button", onclick: () => go(id) },
    el("span.grow", {}, T[id]), el("span.muted", {}, fill(T.of, taken, most)), el("span.bar", {}, part));
}

function aboutCheats() {
  if (!profile.cheats) return T.cheats_none;
  const { own, name, games } = profile.cheats;
  const parts = [own ? T.cheats_own : T.cheats_shared, name, games && count(T.cheats_games, games)];
  return parts.filter(Boolean).join(" · ");
}

function changeCheats() {
  const remove = async () => {
    await ask("DELETE", "cheats").catch((error) => say(error.message));
    dialog.close();
    await load();
  };
  open(T.cheats_database, el("p", {}, fill(T.cheats_about, bytes(profile.max_cheats))), form(async ({ file }) => {
    if (file.size > profile.max_cheats) throw new Error(T.e_cheats_large);
    say(T.uploading);
    // A fifth of the size, which also matters to the proxies on the way.
    const compressed = file.stream().pipeThrough(new CompressionStream("deflate"));
    await ask("PUT", "cheats", await new Response(compressed).blob());
    dialog.close();
    say(T.cheats_sent);
    await load();
  }, T.upload, [field(T.file, "file", { type: "file", accept: ".dat" })],
  [profile.cheats?.own ? button(T.cheats_remove, remove, ".danger") : null, cancel()]));
}

function changePassword() {
  open(T.change_password, form(async (values) => {
    await ask("POST", "password", values);
    dialog.close();
    say(T.password_changed);
  }, T.change, [secret(T.current_password, "current", "current-password"), secret(T.new_password, "new", "new-password", 8)], [cancel()]));
}

function deleteAccount() {
  open(T.delete_account, el("p", {}, T.delete_account_ask), form(async (values) => {
    await ask("POST", "delete", values);
    dialog.close();
    await load();
  }, T.delete_account, [secret(T.password, "password", "current-password")], [cancel()], ".danger"));
}

// The whole page

const DOCK = [
  ["games", "#e86860", [["path", { d: "M11 9h12l3 3v15H11z" }], ["path", { d: "M14 12h9v6h-9z", fill: "#fff" }], ["path", { d: "M15 23h2v4h-2zM19 23h2v4h-2z", fill: "#fff" }]]],
  ["devices", "#36aa8a", [["rect", { x: 9, y: 9, width: 18, height: 8, rx: 2 }], ["rect", { x: 9, y: 19, width: 18, height: 8, rx: 2 }], ["path", { d: "M13 11h10v4H13zM14 21h8v4h-8z", fill: "#fff" }]]],
  ["account", "#9274be", [["circle", { cx: 18, cy: 14, r: 4.5 }], ["path", { d: "M9 27a9 7.500 0 0 1 18 0z" }]]],
];

function dockIcon(color, shapes) {
  return drawing(36, [
    ["rect", { width: 36, height: 36, rx: 9, fill: color }],
    ["rect", { x: 4, y: 4, width: 28, height: 28, rx: 6, fill: "#fff" }],
    ...shapes.map(([tag, attributes]) => [tag, { fill: color, ...attributes }]),
  ]);
}

/** How many there are, and how many there may be. */
function usage(id) {
  const taken = { games: profile.games.filter((g) => !g.revisions[0].deleted), devices: profile.devices };
  return [taken[id].length, profile[`max_${id}`]];
}

function go(id) {
  tab = id;
  draw();
}

function draw() {
  if (!profile.user) return showWelcome(false);
  const { content, tool } = { games: drawGames, devices: drawDevices, account: drawAccount }[tab]();
  const detail = tab === "account" ? null : el("span.muted", {}, fill(T.of, ...usage(tab)));
  const slots = DOCK.map(([id, color, shapes]) => el("button", {
    type: "button", title: T[id], "aria-label": T[id], "aria-current": tab === id && "page",
    onclick: () => go(id),
  }, dockIcon(color, shapes)));
  app.replaceChildren(el("div.app", {},
    el("header.top", {},
      el("div.glass.pill", {}, el("b", {}, "Conchiglia Cloud")),
      el("button.glass.pill.me", { type: "button", onclick: () => go("account"), "aria-label": `${T.account}: ${profile.user}` },
        letter(profile.user, profile.user), el("span.cut", {}, profile.user))),
    el("section.glass.panel", {}, el("header", {}, el("h2.grow", {}, T[tab]), tool, detail), content),
    el("nav.glass.dock", {}, slots)));
}

async function load() {
  try {
    profile = await ask("GET", "profile");
    draw();
  } catch (error) {
    if (profile) say(error.message);
    else app.replaceChildren(el("div.welcome", {}, el("p", {}, error.message)));
  }
}

load();
