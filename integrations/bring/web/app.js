"use strict";
const $ = (id) => document.getElementById(id);
const params = new URLSearchParams(location.search);
const loginToken = new URLSearchParams(location.hash.slice(1)).get("login");
const room = params.get("roomId");
if (/dark|light/.test(params.get("theme"))) document.documentElement.dataset.theme = params.get("theme").match(/dark|light/)[0];

let widgetApi, session, shown;

async function request(path, body, retry = true) {
  const res = await fetch(`api/${path}`, {
    method: body ? "POST" : "GET",
    headers: { "Content-Type": "application/json", Authorization: `Bearer ${session?.token ?? ""}` },
    body: body && JSON.stringify(body),
  });
  const data = await res.json();
  if (res.status === 401 && widgetApi && retry && path !== "session") {
    await signIn(); // e.g. the bridge was restarted
    return request(path, body, false);
  }
  if (!res.ok) throw new Error(data.error);
  return data;
}

async function signIn() {
  session = undefined;
  const { access_token, matrix_server_name } = loginToken ? {} : await widgetApi.requestOpenIDConnectToken();
  session = await request("session", loginToken ? { login: loginToken } : { access_token, matrix_server_name });
  $("mxid").textContent = session.mxid;
}

function row(text, detail, onClick, onRemove) {
  const li = document.createElement("li");
  const main = document.createElement("button");
  main.className = "main";
  main.append(text);
  if (detail) {
    const small = document.createElement("small");
    small.textContent = ` ${detail}`;
    main.append(small);
  }
  main.onclick = onClick;
  li.append(main);
  if (onRemove) {
    const rm = document.createElement("button");
    rm.className = "rm";
    rm.textContent = "✕";
    rm.ariaLabel = `${text} löschen`;
    rm.onclick = onRemove;
    li.append(rm);
  }
  return li;
}

function show(state) {
  if (JSON.stringify(state) === shown) return; // keep keyboard focus while polling
  shown = JSON.stringify(state);
  const linked = "purchase" in state;
  $("list").hidden = !linked;
  $("login").hidden = linked || state.account;
  $("join").hidden = linked || !state.account;
  $("title").textContent = linked ? `${state.name} (${state.purchase.length})` : "Einkaufsliste";
  if (linked) {
    const item = (op, i) => () => act("item", { room, op, ...i });
    $("purchase").replaceChildren(...state.purchase.map((i) => row(i.name, i.spec, item("done", i), item("rm", i))));
    $("recently").replaceChildren(...state.recently.map((i) => row(i.name, i.spec, item("add", i))));
    $("recentlyTitle").hidden = !state.recently.length;
  } else {
    $("lists").replaceChildren(...state.lists.map((name, n) => row(name, "", () => act("join", { room, target: `${n + 1}` }))));
  }
}

async function run(fn) {
  try {
    await fn();
    return true;
  } catch (e) {
    $("status").textContent = `⚠️ ${e.message || e}`;
    return false;
  }
}

const act = (path, body) => run(async () => {
  $("status").textContent = "…";
  show(await request(path, body));
  $("status").textContent = "";
});

function onSubmit(form, handler) {
  form.addEventListener("submit", async (ev) => {
    ev.preventDefault();
    const button = form.querySelector("button");
    button.disabled = true;
    if (await handler(Object.fromEntries(new FormData(form)))) form.reset();
    button.disabled = false;
  });
}

onSubmit($("list").querySelector("form"), ({ text }) => act("item", { room, op: "add", text }));
onSubmit($("join").querySelector("form"), ({ target }) => act("join", { room, target }));
onSubmit($("login"), (data) => run(async () => {
  $("status").textContent = "…";
  const { message } = await request("login", data);
  if (room) show(await request(`state?room=${encodeURIComponent(room)}`));
  else $("login").hidden = true;
  $("status").textContent = room ? "" : message;
}));

run(async () => {
  if (loginToken) {
    history.replaceState(null, "", location.pathname);
    await signIn();
    $("login").hidden = false;
    $("status").textContent = "";
    return;
  }
  if (!room || window.parent === window) throw new Error("Bitte als Widget in einem Matrix-Raum öffnen.");
  // The minified build exports a function returning the module, unlike its README says.
  // "*" because any Matrix client may host us, and nothing secret is sent to the host.
  widgetApi = new (mxwidgets().WidgetApi)(params.get("widgetId"), "*");
  const ready = new Promise((resolve) => widgetApi.once("ready", resolve));
  widgetApi.start();
  await ready;
  await signIn();
  const poll = async () => show(await request(`state?room=${encodeURIComponent(room)}`));
  await poll();
  $("status").textContent = "";
  setInterval(() => document.hidden || run(poll), 5000);
});
