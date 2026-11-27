# Changelog

## Unreleased

- **A release says which version it is.** Its `plugin.toml` now carries the version, so Slipstream's installer can refuse to put back a release older than the one you have.
- **Tasks in the background show under their session.** The working note now lists the shells and monitors a Claude Code session has running in the background as well as its subagents, so a desktop can draw them under the session's trace in a shade of their own. Each is a line of `task`, a tab and its label, after the subagents, up to eight. They don't count as work: a session waiting on a monitor is idle, with the monitor listed under it. A desktop that doesn't know the new lines yet shows each one as another subagent.
- **A task that stops without finishing no longer looks busy.** The working note only went idle when a task finished, so a Claude Code request that failed, or a Codex task you stopped with Esc, left the session showing as working until your next prompt. Claude Code's `StopFailure` and Codex's `Interrupt` hooks now set it idle, quietly, since nothing finished. Claude Code has no hook for Esc yet, so a Claude session you interrupt still shows as working until you next type in it. Run `agent-notify setup` to add the new hooks, and trust Codex's in its `/hooks` screen.
- **No more surprise sign-in pages.** Every agent's hooks used to refresh every agent's limits, so a prompt to Claude could start Antigravity in the background, and an Antigravity whose login had lapsed opened a Google sign-in page each time. Each agent's hooks now ask only for its own limits, and Antigravity is left alone for an hour after it fails to answer. The card says to run `agy` to sign in.
- **`keep codex` runs the session in your terminal.** Codex now runs every session in one shared background server unless told otherwise, so its sessions left their notes on that server rather than in any window, were lost at logout, and left the terminal asking whether to close. Started or reopened through `keep`, a Codex that knows `--no-daemon` runs the session itself, in the window, as it used to.
- **A Codex, Gemini or Antigravity session reopened at login comes back at the next one too.** They only run their start hook once the first prompt goes in, so a session brought back by a logout and not typed into left no note, was lost at the following logout, and left the terminal asking whether to close. Their notes now reopen them through `keep`, which leaves the note again straight away.
- **A kept session's work counts to the window it's attached to.** Desktops tell how much each app is using by its cgroup, and a background session sat in the cgroup of whichever terminal first started Claude's background service, so its work was counted there, or to a window long closed. The hooks now ask systemd to move the session in with the tab it's attached to, and it follows the window you attach from next. systemd only does this for a terminal that hands its cgroups over to the app, as Konsole does; anywhere else the session stays where it was. Nothing else about the session changes.

## 0.2.0 - 2026-10-28

- **The card shows your agents inside Slipstream's sandbox.** It reads the config to know which agents to show, but its `plugin.toml` didn't name that folder, so a sandboxed card found no agents. It's named now.
- **The release is signed,** with a `.sig` beside the bundle, so Slipstream can check who made it before installing it.
- **No more phantom sessions.** Claude Code starts a spare background session ahead of time so the next one opens at once, and its start hook used to leave notes for it as though someone were working there: an extra idle trace on Slipstream's faded desktop, and a session to bring back that was nobody's. A spare leaves no notes until a job takes it.
- **Every kept session carries on through a logout in Slipstream.** One sitting at its prompt used to be stopped at logout and opened again at login; it now keeps running, and its window attaches to it again. Closing a window still stops a session with nothing under way.
- **A session waiting on your answer carries on through a logout.** `keep` stopped a background session at logout unless it was working, which lost the question it was waiting to ask you; one waiting on you now stays, as a working one does.
- **A session attached from a second window is left to that window.** When the first window's attach ends after that, it used to stop the session under the window now showing it; it now leaves the session running, and isn't brought back at login with it, since the other window has it.
- **The card is your plan limits and nothing else.** It no longer lists the open sessions, since whoever opens the panel is working with them already, and it leaves the chip to show the first gauges rather than how many sessions are working. It reads only the usage cache now, and the hooks no longer leave a marker for a session waiting on you.
- **Each plan limit says how long its window is,** as `window` in seconds beside `resets`, so a desktop can show how far through the window you are. It's left out where the length isn't known.
- **`usage-agents` chooses whose limits are reported,** for when you use an agent without wanting its limits on show. Every agent wired up is reported if it's left out.

## 0.1.0 - 2026-10-23

The first release on its own. agent-notify used to come with Slipstream; it is now a project of its own, and a plugin for Slipstream's plugin panel.

- **A card for Slipstream's plugin panel.** `agent-notify card` lists each open session, what it is doing, how many subagents it has working and whether it is waiting on you, with your plan limits as gauges. It only reads the folders its `plugin.toml` names.
- **The hooks leave the command that reopens a session,** so Slipstream brings it back with the layout. A separate script did this before, and `agent-notify setup` replaces its hook.
- **The hooks keep the plan limits fresh,** so they and their alerts no longer wait for something to ask for them.
- **The release is the plugin folder, packed,** with its SHA-256 beside it and an attestation of where it was built.
- **`agent-notify bar` is gone;** the card replaces it.
