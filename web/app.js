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
    of: "{} of {}", last: "Last synchronization: {}, {}",
    no_games: "No saves yet. Add a device, and play.",
    search: "Search", no_match: "No game matches.",
    no_devices: "No devices yet.", devices_about: "Each one has a token of its own, and can be removed at any time.",
    versions: ["1 version", "{} versions"], deleted: "Deleted", slot: "Slot {}",
    rename: "Rename", slot_name: "Name of this save slot", save: "Save",
    renamed: "Renamed. Devices get the name the next time they synchronize.",
    current: "Current", from: "from {}", restore: "Restore", download: "Download",
    restore_ask: "Bring this version back to every device?",
    restored: "The version is current again. Devices get it the next time they synchronize.",
    delete_save: "Delete from the cloud", delete_save_ask: "Delete all the versions of this save from the cloud? Devices keep theirs, and send it again if it is played or synchronized there.",
    add_device: "Add a device", which: "What do you want to connect?", computer: "Computer",
    device_name: "Name of the device", create: "Show the code",
    revoke: "Remove", revoke_ask: "Remove {}? Its token stops working at once. The saves stay.",
    never: "Never used", used: "Used {}",
    scan_1: "Open Conchiglia on the console and press X for the settings.",
    scan_2: "Choose “Shared saves”, then “Scan the QR code”.",
    scan_3: "Point the outer camera at this code.",
    show_1: "On the computer, open Conchiglia and select the cloud at the top of the window.",
    show_2: "Turn the webcam on and show it this code.",
    show_3: "Is this page open on that computer? Copy the text below and paste it there instead.",
    once: "The code is only shown now. If you lose it, remove the device and add it again.",
    by_hand: "To type it instead", code: "The code as text", server: "Server", token: "Token",
    copy: "Copy", copied: "Copied", done: "Done", cancel: "Cancel", close: "Close",
    no_console: "A console cannot reach the address of this page, since localhost only means something on this computer. Open the page with the address of the server, or set CONCHIGLIA_CLOUD_CONSOLE_URL on the server.",
    since: "Here since {}", access: "Access", deletion: "Deletion",
    password_about: "After a change, other browsers have to sign in again. Devices go on as before.",
    change_password: "Change the password", current_password: "Current password",
    new_password: "New password, at least 8 characters", change: "Change",
    password_changed: "Password changed. Other browsers have to sign in again.",
    delete_account: "Delete the account", delete_account_ask: "This deletes your account and all the saves on this server, for good. Those on your devices stay.",
    delete: "Delete", now: "just now",
    cheats: "Cheats", cheats_database: "Cheat database", cheats_own: "Yours", cheats_shared: "That of the server",
    cheats_games: ["1 game", "{} games"], cheats_none: "None. Upload one to use cheats on your consoles.",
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
    of: "{} di {}", last: "Ultima sincronizzazione: {}, {}",
    no_games: "Ancora nessun salvataggio. Aggiungi un dispositivo e gioca.",
    search: "Cerca", no_match: "Nessun gioco corrisponde.",
    no_devices: "Ancora nessun dispositivo.", devices_about: "Ognuno ha un token tutto suo e può essere rimosso in qualsiasi momento.",
    versions: ["1 versione", "{} versioni"], deleted: "Eliminato", slot: "Slot {}",
    rename: "Rinomina", slot_name: "Nome di questo slot", save: "Salva",
    renamed: "Rinominato. I dispositivi riceveranno il nome alla prossima sincronizzazione.",
    current: "Attuale", from: "da {}", restore: "Ripristina", download: "Scarica",
    restore_ask: "Riportare questa versione su tutti i dispositivi?",
    restored: "La versione è di nuovo quella attuale. I dispositivi la riceveranno alla prossima sincronizzazione.",
    delete_save: "Elimina dal cloud", delete_save_ask: "Eliminare dal cloud tutte le versioni di questo salvataggio? I dispositivi tengono il loro, e lo inviano di nuovo se lì viene giocato o sincronizzato.",
    add_device: "Aggiungi un dispositivo", which: "Che cosa vuoi collegare?", computer: "Computer",
    device_name: "Nome del dispositivo", create: "Mostra il codice",
    revoke: "Rimuovi", revoke_ask: "Rimuovere {}? Il suo token smette subito di funzionare. I salvataggi restano.",
    never: "Mai usato", used: "Usato {}",
    scan_1: "Apri Conchiglia sulla console e premi X per le impostazioni.",
    scan_2: "Scegli «Salvataggi condivisi», poi «Scansiona il codice QR».",
    scan_3: "Inquadra questo codice con la fotocamera esterna.",
    show_1: "Sul computer, apri Conchiglia e scegli la nuvola in alto nella finestra.",
    show_2: "Accendi la webcam e mostrale questo codice.",
    show_3: "Questa pagina è aperta proprio su quel computer? Allora copia il testo qui sotto e incollalo lì.",
    once: "Il codice si vede solo ora. Se lo perdi, rimuovi il dispositivo e aggiungilo di nuovo.",
    by_hand: "Per inserirlo a mano", code: "Il codice come testo", server: "Server", token: "Token",
    copy: "Copia", copied: "Copiato", done: "Fatto", cancel: "Annulla", close: "Chiudi",
    no_console: "Una console non può raggiungere l'indirizzo di questa pagina, perché localhost ha senso solo su questo computer. Apri la pagina con l'indirizzo del server, o imposta CONCHIGLIA_CLOUD_CONSOLE_URL sul server.",
    since: "Qui dal {}", access: "Accesso", deletion: "Eliminazione",
    password_about: "Se la cambi, gli altri browser devono accedere di nuovo. I dispositivi continuano come prima.",
    change_password: "Cambia la password", current_password: "Password attuale",
    new_password: "Nuova password, almeno 8 caratteri", change: "Cambia",
    password_changed: "Password cambiata. Gli altri browser devono accedere di nuovo.",
    delete_account: "Elimina l'account", delete_account_ask: "Elimina per sempre il tuo account e tutti i salvataggi su questo server. Quelli sui tuoi dispositivi restano.",
    delete: "Elimina", now: "proprio ora",
    cheats: "Trucchi", cheats_database: "Database dei trucchi", cheats_own: "Il tuo", cheats_shared: "Quello del server",
    cheats_games: ["1 gioco", "{} giochi"], cheats_none: "Nessuno. Caricane uno per usare i trucchi sulle tue console.",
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

const part = (left, top, right, bottom, radius, extra) =>
  ["rect", { x: left, y: top, width: right - left, height: bottom - top, rx: radius, ...extra }];
/** What is behind can be seen through it. */
const HOLE = { class: "hole" };
const BUTTONS = [part(16.5, 70, 28.5, 75, 1, HOLE), part(20, 66.5, 25, 78.5, 1, HOLE),
  part(74, 65, 81, 72, 3.5, HOLE), part(74, 74, 81, 81, 3.5, HOLE)];

/** The color of each drawing, and what it is made of: 100 wide and tall. */
const SIGNS = {
  games: ["#da2c34", [part(17, 8, 83, 92, 9), part(29, 20, 71, 50, 4, HOLE),
    ...[29, 40, 51, 62].map((x) => part(x, 68, x + 8, 84, 2, HOLE))]],
  devices: ["#524ace", [part(12, 6, 88, 47, 8), part(12, 52, 88, 93, 8),
    part(29, 13, 71, 40, 3, HOLE), part(31, 59, 69, 86, 3, HOLE), ...BUTTONS]],
  account: ["#34353c", [["circle", { cx: 50, cy: 30, r: 21 }], ["path", { d: "M10 92a40 34 0 0 1 80 0z" }]]],
  dsi: ["#0092b6", [part(12, 6, 88, 47, 8), part(12, 52, 88, 93, 8),
    part(26, 11, 74, 42, 3, HOLE), part(31, 58, 69, 87, 3, HOLE), ...BUTTONS]],
  n3ds: ["#da2c34", [part(8, 6, 92, 47, 8), part(8, 52, 92, 93, 8), part(18, 12, 82, 41, 3, HOLE),
    part(33, 59, 67, 86, 3, HOLE), ["circle", { cx: 21, cy: 66, r: 5.5, ...HOLE }],
    part(15, 77.5, 27, 82, 1, HOLE), part(18.75, 74, 23.25, 85.5, 1, HOLE),
    part(75, 62, 83, 70, 4, HOLE), part(75, 74, 83, 82, 4, HOLE)]],
  computer: ["#1a9440", [part(6, 12, 94, 72, 8), part(14, 20, 86, 64, 3, HOLE), part(42, 70, 58, 84, 0), part(26, 82, 74, 90, 4)]],
};

/** Puts a drawing in a button, which takes its color. */
function sign(id, node) {
  const [color, shapes] = SIGNS[id];
  node.style.setProperty("--color", color);
  const svg = drawing(100, shapes);
  svg.classList.add("sign");
  node.prepend(svg);
  return node;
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
  dialog.classList.remove("wide");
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
  const header = el("header", {}, el("img", { src: "icon.png", alt: "" }),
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
  app.replaceChildren(el("div.welcome", {}, el("section.card.stack", {}, header, content, closed)));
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

/** What stands for a GBA game: a cartridge with its initials. */
function cartridge(text) {
  const words = text.split(/[(\[]/)[0].split(/[^\p{L}\p{N}'’]+/u).filter(Boolean);
  let sum = 0;
  for (const c of text) sum = (sum * 31 + c.codePointAt(0)) >>> 0;
  const [light, dark] = PLASTIC[sum % PLASTIC.length];
  const node = el("span.cartridge", { "aria-hidden": "true" },
    el("span", {}, words.slice(0, 2).map((word) => [...word][0]).join("").toUpperCase()));
  node.style.color = dark;
  node.style.background = `linear-gradient(${light}, ${dark})`;
  return node;
}
const PLASTIC = [["#ffb080", "#e26068"], ["#68cec4", "#248092"], ["#b0a0ff", "#6c58c8"], ["#84c4ff", "#3a70cc"], ["#a4dc84", "#42925c"], ["#ffd67a", "#d08838"]];

/** Those that the server could not find, so as not to ask again. */
const missing = new Set();

/** A game in its frame, with its cover. Until that arrives, or if there is none, there is something in its place. */
function picture(game) {
  const [kind, id] = game.key.split(":");
  const inside = el("span.inside", {}, kind === "gba" ? cartridge(game.title || id) : letter(name(game), id.slice(0, 4)));
  const node = el("span.frame", {}, inside);
  const code = /^nds:([A-Z0-9]{4})-/.exec(game.key)?.[1];
  if (!profile.covers || !code || missing.has(code)) return node;
  const cover = el("img", {
    src: `api/covers/${code}`, alt: "", loading: "lazy",
    onload: () => inside.replaceChildren(cover),
    onerror: () => { missing.add(code); cover.remove(); },
  });
  inside.append(cover);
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
  const latest = profile.devices.filter((d) => d.seen).sort((a, b) => b.seen - a.seen)[0];
  const about = latest && [el("span.dot.good"), fill(T.last, latest.name, ago(latest.seen))];
  if (!games.length) return { about, content: el("p.empty", {}, T.no_games) };

  const tiles = games.map((game) => [tile(game), searchable(`${name(game)} ${game.key.split(":")[1]}`)]);
  const nothing = el("p.empty", { role: "status" });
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
  return { about, search: input, content: [el("div.grid", {}, tiles.map(([node]) => node)), nothing] };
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
  return {
    about: T.devices_about,
    action: button(T.add_device, chooseDevice, ".primary"),
    content: profile.devices.length ? el("ul.rows", {}, profile.devices.map(row)) : el("p.empty", {}, T.no_devices),
  };
}

const KINDS = { dsi: "Nintendo DSi", n3ds: "Nintendo 3DS", computer: T.computer };

function chooseDevice() {
  const choice = ([kind, text]) =>
    sign(kind, el("button.choice", { type: "button", onclick: () => nameDevice(kind) }, el("b", {}, text)));
  open(T.add_device, el("p.muted", {}, T.which), el("div.choices", {}, Object.entries(KINDS).map(choice)),
    el("div.actions", {}, cancel()));
}

function nameDevice(kind) {
  const console = kind !== "computer";
  if (console && !profile.console) return open(KINDS[kind], el("p.problem", {}, T.no_console), el("div.actions", {}, cancel(T.close)));
  open(KINDS[kind], form(async (values) => {
    const device = await ask("POST", "devices", { name: values.name, console });
    showDevice(device, console);
    await load();
  }, T.create, [field(T.device_name, "name", { value: KINDS[kind], maxlength: 40, autocomplete: "off" })], [cancel()]));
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
  const steps = console ? [T.scan_1, T.scan_2, T.scan_3] : [T.show_1, T.show_2, T.show_3];
  const by_hand = el("details", {}, el("summary", {}, T.by_hand), el("div.stack", {},
    copyable(T.server, device.server), copyable(T.user, device.user), copyable(T.token, device.token)));
  open(device.name, el("div.scan", {},
    device.qr && drawQr(device.qr),
    el("div.stack", {}, el("ol", {}, steps.map((s) => el("li", {}, s))),
      console ? by_hand : copyable(T.code, device.code),
      el("p.small.problem", {}, T.once))),
  el("div.actions", {}, button(T.done, () => dialog.close(), ".primary")));
  dialog.classList.add("wide");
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
  const section = (title, ...content) => el("section.part", {}, el("h2", {}, title), ...content);
  const content = el("div.stack.sections", {},
    section(T.cheats, el("ul.rows", {}, row(T.cheats_database, aboutCheats(), button(profile.cheats ? T.change : T.upload, changeCheats)))),
    section(T.access, el("ul.rows", {}, row(T.password, T.password_about, button(T.change, changePassword)))),
    section(T.deletion, el("ul.rows", {}, row(T.delete_account, T.delete_account_ask, button(T.delete, deleteAccount, ".danger")))));
  return { title: profile.user, about: fill(T.since, since), action: button(T.logout, signOut), content };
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

/** How many there are, and how many there may be. */
function usage(id) {
  const taken = { games: profile.games.filter((g) => !g.revisions[0].deleted), devices: profile.devices };
  return [taken[id].length, profile[`max_${id}`]];
}

function go(id) {
  tab = id;
  draw();
  app.querySelector("[aria-current]").focus();
}

/** One of the round buttons. Its name shows up below it. */
const tool = (id) => sign(id, el("button.tool", {
  type: "button", "aria-label": T[id], "aria-current": tab === id && "page", onclick: () => go(id),
}, el("span.bubble", { "aria-hidden": "true" }, T[id])));

function draw() {
  if (!profile.user) return showWelcome(false);
  const page = { games: drawGames, devices: drawDevices, account: drawAccount }[tab]();
  app.replaceChildren(el("div.app", {},
    el("nav.tools", {}, tool("games"), tool("devices"), page.search ?? el("span.grow"), tool("account")),
    el("header", {},
      el("div.grow", {}, el("h1.cut", {}, page.title ?? T[tab]), el("p.muted", {}, page.about)), page.action),
    el("section", {}, page.content),
    el("footer", {},
      el("span.cut", {}, `Conchiglia Cloud · ${profile.user}`),
      tab === "account" ? null : el("span", {}, fill(T.of, ...usage(tab))))));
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
