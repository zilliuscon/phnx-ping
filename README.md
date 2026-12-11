this is a vibecoded plugin

# Custom Ping for Discord Phoenix (Sunbird)

Plays a sound file of your choice when you get a DM or mention. Desktop only (Windows, macOS, Linux).

**Status: untested.** The code was written against `phoenix.d.ts` but never compiled or run.
Expect to fix small things on first build.

## How it works
- `custom-ping.js` is the Sunbird plugin. It watches `messageCreate`, decides if it is a ping, and calls the native library.
- `src/lib.rs` is the native library. It exports `customping_play`, which plays the file with `rodio`.
- The library does not hook Discord. Discord's own ping still plays too (see Limitations).

## Setup
1. Put this folder in a GitHub repo, push, then tag a release: `git tag v0.1.0 && git push --tags`.
2. When Actions finishes, open the release. Copy the asset URL for your OS, and the text inside its matching `.sha256` file.
3. In Discord: Settings > Sunbird > install `custom-ping.js` from file.
4. Open the plugin's settings. Paste the URL and SHA-256, set the sound file path and volume.
5. Press "Play test sound". Sunbird shows a warning when a plugin first loads a native library; accept it.

If loading throws a permissions error, add `http` to the `// @permissions` line in `custom-ping.js`, then reinstall the plugin (Sunbird rejects permission changes on update).

## Limitations
- Discord's built-in ping still plays. Sunbird's `notification-volume` plugin can turn app sounds down; I haven't checked whether it can silence them.
- It plays for every DM/mention, including muted channels and the channel you are looking at. The API gives no mute state.
- Role mentions are not detected.
- Android and iOS are not supported.
