// @description Plays a sound file of your choice when you get a DM or mention (Desktop)
// @version 0.1.0
// @author you
// @platform desktop
// @permissions gateway discord native

const settings = phoenix.settings.define({
  note: {
    type: "notice",
    title: "Setup",
    description:
      "Paste the library URL and SHA-256 for your OS from the custom-ping GitHub release, then set a sound file path. Discord's own ping still plays too.",
  },
  libraryUrl: { type: "text", title: "Library URL (https)", default: "" },
  librarySha256: { type: "text", title: "Library SHA-256", default: "" },
  soundPath: {
    type: "text",
    title: "Sound file path",
    description: "Full path to an .mp3, .wav, .ogg or .flac file on this computer",
    default: "",
  },
  volume: { type: "number", title: "Volume (0-200)", default: 100 },
  trigger: {
    type: "select",
    title: "Play for",
    options: [
      { value: "both", label: "DMs and mentions" },
      { value: "dms", label: "DMs only" },
      { value: "mentions", label: "Mentions only" },
    ],
    default: "both",
  },
  ignoreBots: { type: "switch", title: "Ignore bots", default: true },
  test: { type: "button", title: "Play test sound", onPress: () => playSound(true) },
});

let myId = null;
let lib = null; // native library id once loaded
let loading = null;

phoenix.discord
  .me()
  .then((u) => { if (u) myId = u.id; })
  .catch(() => {});

if (phoenix.gateway.ready) {
  phoenix.on(phoenix.gateway.ready, (r) => { myId = r.user.id; });
}

async function ensureLib() {
  if (lib !== null) return lib;
  if (!phoenix.native) throw new Error("native permission not granted");
  if (!settings.libraryUrl || !settings.librarySha256) {
    throw new Error("set the library URL and SHA-256 in this plugin's settings");
  }
  loading ??= phoenix.native
    .load(settings.libraryUrl.trim(), settings.librarySha256.trim())
    .then((id) => { lib = id; return id; })
    .finally(() => { loading = null; });
  return loading;
}

async function playSound(isTest) {
  try {
    const id = await ensureLib();
    const vol = Math.max(0, Math.min(200, Number(settings.volume) || 0));
    const reply = phoenix.native.call(id, "customping_play", `${vol}\n${settings.soundPath}`);
    if (reply && reply.startsWith("error")) throw new Error(reply);
    if (isTest) phoenix.ui.toast("Playing test sound");
  } catch (e) {
    phoenix.log.error(String(e));
    if (isTest) phoenix.ui.toast(`Custom Ping: ${e}`);
  }
}

function shouldPing(m) {
  if (myId && m.author?.id === myId) return false;
  if (settings.ignoreBots && m.author?.bot) return false;
  const isDm = !m.guild_id;
  const mentioned =
    !!myId && (m.mention_everyone || (m.mentions ?? []).some((u) => u.id === myId));
  switch (settings.trigger) {
    case "dms": return isDm;
    case "mentions": return mentioned;
    default: return isDm || mentioned;
  }
}

if (phoenix.gateway.messageCreate) {
  phoenix.on(phoenix.gateway.messageCreate, (message) => {
    if (shouldPing(message)) playSound(false);
  });
} else {
  phoenix.log.warn("messageCreate is missing on this Discord build");
}
