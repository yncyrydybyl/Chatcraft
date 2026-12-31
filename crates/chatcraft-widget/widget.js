import start from "./chatcraft.js";

const note = document.getElementById("note");
if (new URLSearchParams(location.search).has("widgetId")) {
  // Keep what Element says until the program listens.
  const early = [];
  const keep = (e) => early.push(e);
  addEventListener("message", keep);
  start({ module_or_path: "chatcraft_bg.wasm" }).then(
    async () => {
      note.remove();
      // The program sets itself up in the next moments.
      while (!window.chatcraftListens) await new Promise((r) => setTimeout(r, 10));
      removeEventListener("message", keep);
      for (const e of early) dispatchEvent(new MessageEvent("message", { data: e.data, origin: e.origin, source: e.source }));
    },
    (e) => { note.textContent = `The inventory could not start: ${e}`; },
  );
} else {
  const address = `${location.origin}${location.pathname}#/?user=$matrix_user_id&theme=$org.matrix.msc2873.client_theme`;
  note.textContent = `This page is a widget. In an encrypted Element room, send: /addwidget ${address}`;
}
