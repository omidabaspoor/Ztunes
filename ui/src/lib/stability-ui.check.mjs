// Structural checks for the Windows stabilization contract. These complement svelte-check: the
// types can still pass if a future cleanup silently removes the only renderer heartbeat or all
// controls from an undecorated window.
import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const read = (name) => readFileSync(join(here, name), 'utf8');
const ok = (condition, message) => {
	if (!condition) throw new Error(message);
};

const win = read('win.svelte.ts');
ok(win.includes("invoke('ui_heartbeat')"), 'renderer heartbeat command disappeared');
ok(/setInterval\(heartbeat,\s*2_000\)/.test(win), 'renderer heartbeat is not periodic');
ok(win.includes('clearInterval(heartbeatTimer)'), 'renderer heartbeat timer leaks after teardown');

const top = read('shell/TopBar.svelte');
ok(top.includes("win.chrome === 'off'"), 'custom window controls are not frame-gated');
ok(top.includes('aria-label="Minimize window"'), 'undecorated window has no minimize control');
ok(top.includes("'Maximize window'"), 'undecorated window has no maximize control');
ok(top.includes('aria-label="Close window"'), 'undecorated window has no close control');
ok(top.includes('w?.close()'), 'close control is not wired to Tauri');

console.log('ok - Windows renderer heartbeat and custom chrome contract');
