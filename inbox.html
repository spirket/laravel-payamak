<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="robots" content="noindex">
<title>Text messages</title>
<style>
:root { color-scheme: light dark; --line: light-dark(#e2e2de, #34342f); --muted: light-dark(#66665f, #a3a39a); }
body { margin: 0 auto; max-width: 44rem; padding: 2rem 1rem; font: 1rem/1.7 system-ui, Tahoma, sans-serif; background: light-dark(#fafaf8, #181816); color: light-dark(#1c1c1a, #ededea); }
h1 { font-size: 1.25rem; margin: 0 0 1rem; }
ul { list-style: none; margin: 0; padding: 0; }
li { padding: 1rem 0; border-top: 1px solid var(--line); overflow-wrap: anywhere; }
p { margin: 0; }
.about, .empty { color: var(--muted); font-size: .875rem; }
.about { display: flex; flex-wrap: wrap; gap: 0 1rem; }
.text { white-space: pre-wrap; }
.failed, .unconfirmed { color: light-dark(#a3271b, #ff9b8f); }
</style>
</head>
<body>
<h1>Text messages</h1>
<p class="empty" id="note">Loading…</p>
<ul id="messages"></ul>
<script>
// The address of the inbox's JSON. Change it when your route has another one.
const address = "/payamak";
const list = document.getElementById("messages");
const note = document.getElementById("note");

function add(parent, name, text, className) {
  const element = parent.appendChild(document.createElement(name));
  element.textContent = text;
  if (className) element.className = className;
  if (className === "text") element.dir = "auto";

  return element;
}

function show(message) {
  const item = document.createElement("li");
  const about = add(item, "p", "", "about");
  add(about, "strong", message.to);
  add(about, "span", message.status, message.status);
  if (message.provider) add(about, "span", message.provider);
  if (message.voice) add(about, "span", "voice call");
  add(about, "time", new Date(message.created_at).toLocaleString());
  if (message.text) add(item, "p", message.text, "text");
  if (message.template) add(add(item, "p", "Template "), "strong", message.template);
  if (message.vars) add(item, "p", JSON.stringify(message.vars), "text");
  if (message.error) add(item, "p", message.error, "failed");

  return item;
}

async function load() {
  try {
    const answer = await fetch(address, { headers: { Accept: "application/json" } });
    if (!answer.ok) throw new Error(`HTTP ${answer.status}`);
    const { data } = await answer.json();
    list.replaceChildren(...data.map(show));
    note.textContent = data.length ? "" : "No messages yet. They appear here when the application sends one.";
  } catch (error) {
    note.textContent = `The messages can't be read: ${error.message}.`;
  }
  setTimeout(load, 5000);
}
load();
</script>
</body>
</html>
