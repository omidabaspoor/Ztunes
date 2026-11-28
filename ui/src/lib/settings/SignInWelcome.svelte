<script lang="ts">
	/** Signed-out Home entry point: one clear action, without blocking anonymous listening. */
	import Logo from '$lib/kit/Logo.svelte';
	import Modal from '$lib/kit/Modal.svelte';
	import * as api from '$lib/api';
	import { startSignIn } from '$lib/player.svelte';

	let chromeOpen = $state(false);
	let findingChrome = $state(false);
	let profiles = $state<api.ChromeProfile[]>([]);
	let chromeError = $state('');

	async function findChromeAccounts() {
		findingChrome = true;
		chromeError = '';
		try {
			profiles = await api.chromeProfiles();
			if (!profiles.length) chromeError = "Chrome profiles weren't found on this Windows account.";
			chromeOpen = true;
		} catch {
			profiles = [];
			chromeError = "Chrome profiles couldn't be read. You can still continue with Google.";
			chromeOpen = true;
		} finally {
			findingChrome = false;
		}
	}

	function choose(profile: api.ChromeProfile) {
		chromeOpen = false;
		startSignIn(false, profile.email ?? undefined);
	}
</script>

<section class="welcome" aria-labelledby="ztunes-welcome-title">
	<div class="signal" aria-hidden="true"></div>
	<div class="copy">
		<div class="eyebrow"><span></span> Your music, uninterrupted</div>
		<h2 id="ztunes-welcome-title">Bring your YouTube Music<br />into Ztunes.</h2>
		<p>
			Your library and playlists stay online. Download only what you want, then replay it locally
			without using data.
		</p>
		<div class="actions">
			<div class="buttons">
				<button type="button" class="google" onclick={() => startSignIn()}>
					<svg viewBox="0 0 24 24" aria-hidden="true">
						<path fill="#4285f4" d="M21.6 12.23c0-.71-.06-1.4-.18-2.07H12v3.92h5.38a4.6 4.6 0 0 1-2 3.01v2.55h3.24c1.9-1.75 2.98-4.33 2.98-7.41Z" />
						<path fill="#34a853" d="M12 22c2.7 0 4.98-.9 6.63-2.43l-3.24-2.55c-.9.6-2.05.96-3.39.96-2.61 0-4.82-1.76-5.61-4.13H3.04v2.63A10 10 0 0 0 12 22Z" />
						<path fill="#fbbc05" d="M6.39 13.85A6.02 6.02 0 0 1 6.07 12c0-.64.11-1.27.32-1.85V7.52H3.04A10 10 0 0 0 2 12c0 1.61.39 3.14 1.04 4.48l3.35-2.63Z" />
						<path fill="#ea4335" d="M12 6.02c1.47 0 2.78.5 3.82 1.49l2.87-2.87A9.62 9.62 0 0 0 12 2a10 10 0 0 0-8.96 5.52l3.35 2.63C7.18 7.78 9.39 6.02 12 6.02Z" />
					</svg>
					Continue with Google
				</button>
				<button type="button" class="chrome" onclick={findChromeAccounts} disabled={findingChrome}>
					<svg viewBox="0 0 24 24" aria-hidden="true">
						<path fill="#ea4335" d="M12 2a10 10 0 0 1 8.65 5H11.9a5 5 0 0 0-4.33 2.5L4.7 4.53A9.97 9.97 0 0 1 12 2Z" />
						<path fill="#fbbc04" d="M4.7 4.53 9.08 12a3 3 0 0 0 1.42 2.58l-2.88 4.98A10 10 0 0 1 4.7 4.53Z" />
						<path fill="#34a853" d="M7.62 19.56 12 12h8.65A10 10 0 0 1 7.62 19.56Z" />
						<circle cx="12" cy="12" r="3.2" fill="#4285f4" stroke="white" stroke-width="1" />
					</svg>
					{findingChrome ? 'Finding accounts…' : 'Use Chrome account'}
				</button>
			</div>
			<span class="privacy">Private Google confirmation · Ztunes never sees your password</span>
		</div>
		<ul aria-label="Ztunes benefits">
			<li><i></i> Online playlists</li>
			<li><i></i> Local downloads</li>
			<li><i></i> No paywall</li>
		</ul>
	</div>
	<div class="mark" aria-hidden="true"><Logo size={220} glow /></div>
</section>

<Modal bind:open={chromeOpen} title="Choose a Chrome account" width={430}>
	<p class="mb-4 text-sm leading-5 text-text-subdued">
		Ztunes reads the profile names you choose to show here—never Chrome cookies, passwords, or browsing history.
	</p>
	{#if profiles.length}
		<div class="flex flex-col gap-2" role="list" aria-label="Chrome profiles">
			{#each profiles as profile (profile.id)}
				<button type="button" class="profile" onclick={() => choose(profile)}>
					<span class="avatar">{(profile.label || profile.email || '?').slice(0, 1).toUpperCase()}</span>
					<span class="min-w-0 flex-1 text-left">
						<span class="flex items-center gap-2 text-sm font-bold text-white">
							{profile.label}
							{#if profile.lastUsed}<small>Last used</small>{/if}
						</span>
						{#if profile.email}<span class="block truncate text-xs text-text-subdued">{profile.email}</span>{/if}
					</span>
					<span class="text-text-dim" aria-hidden="true">›</span>
				</button>
			{/each}
		</div>
		<p class="mt-4 text-xs leading-4 text-text-dim">Google will ask you to confirm in Ztunes's sign-in window.</p>
	{:else}
		<div class="rounded-lg border border-white/8 bg-black/20 p-4">
			<p class="text-sm font-bold text-white">No account to show</p>
			<p class="mt-1 text-sm leading-5 text-text-subdued">{chromeError}</p>
		</div>
	{/if}
	{#snippet footer()}
		<button type="button" class="btn-outline" onclick={() => (chromeOpen = false)}>Cancel</button>
		<button type="button" class="btn-accent" onclick={() => { chromeOpen = false; startSignIn(); }}>Continue with Google</button>
	{/snippet}
</Modal>

<style>
	.welcome {
		position: relative;
		display: grid;
		min-height: 310px;
		container-type: inline-size;
		grid-template-columns: minmax(0, 1fr) 244px;
		overflow: hidden;
		border: 1px solid rgb(255 255 255 / 0.08);
		border-radius: 18px;
		background: #09090b;
		box-shadow: 0 24px 80px rgb(0 0 0 / 0.22);
	}
	.signal {
		position: absolute;
		inset: 0;
		background:
			radial-gradient(70% 120% at 100% 52%, rgb(255 11 43 / 0.2), transparent 66%),
			linear-gradient(90deg, transparent 58%, rgb(255 255 255 / 0.025));
		pointer-events: none;
	}
	.signal::after {
		content: '';
		position: absolute;
		top: 0;
		bottom: 0;
		left: 0;
		width: 3px;
		background: #ff1838;
		box-shadow: 0 0 24px rgb(255 24 56 / 0.55);
	}
	.copy {
		position: relative;
		z-index: 1;
		display: flex;
		min-width: 0;
		flex-direction: column;
		align-items: flex-start;
		padding: 32px 16px 26px 36px;
	}
	.eyebrow {
		display: flex;
		align-items: center;
		gap: 9px;
		margin-bottom: 12px;
		color: #ff6175;
		font-size: 11px;
		font-weight: 700;
		letter-spacing: 0.13em;
		text-transform: uppercase;
	}
	.eyebrow span {
		width: 18px;
		height: 1px;
		background: currentColor;
	}
	h2 {
		margin: 0;
		color: white;
		font-size: clamp(30px, 4vw, 47px);
		font-weight: 750;
		letter-spacing: -0.043em;
		line-height: 0.98;
	}
	.copy > p {
		max-width: 610px;
		margin: 16px 0 20px;
		color: #aaaab1;
		font-size: 14px;
		line-height: 1.5;
	}
	.actions {
		display: flex;
		flex-direction: column;
		align-items: flex-start;
		gap: 8px;
	}
	.buttons { display: flex; flex-wrap: wrap; gap: 8px; }
	.google {
		display: inline-flex;
		height: 44px;
		flex: none;
		align-items: center;
		gap: 10px;
		border: 0;
		border-radius: 999px;
		background: white;
		padding: 0 19px 0 14px;
		color: #111114;
		font-size: 14px;
		font-weight: 700;
		transition: transform 120ms ease, background-color 120ms ease;
	}
	.google:hover { background: #f1f1f3; transform: translateY(-1px); }
	.google:active { transform: translateY(0) scale(0.98); }
	.google:focus-visible { outline: 2px solid white; outline-offset: 3px; }
	.google svg { width: 20px; height: 20px; }
	.chrome {
		display: inline-flex;
		height: 44px;
		align-items: center;
		gap: 9px;
		border: 1px solid rgb(255 255 255 / 0.17);
		border-radius: 999px;
		background: rgb(255 255 255 / 0.035);
		padding: 0 17px 0 13px;
		color: #efeff2;
		font-size: 14px;
		font-weight: 700;
		transition: border-color 120ms ease, background-color 120ms ease, transform 120ms ease;
	}
	.chrome:hover { border-color: rgb(255 255 255 / 0.35); background: rgb(255 255 255 / 0.07); transform: translateY(-1px); }
	.chrome:active { transform: translateY(0) scale(.98); }
	.chrome:focus-visible { outline: 2px solid white; outline-offset: 3px; }
	.chrome:disabled { cursor: wait; opacity: .55; transform: none; }
	.chrome svg { width: 20px; height: 20px; }
	.privacy { color: #72727b; font-size: 11px; line-height: 1.35; }
	.profile {
		display: flex;
		min-height: 62px;
		align-items: center;
		gap: 12px;
		border: 1px solid rgb(255 255 255 / .08);
		border-radius: 10px;
		background: rgb(255 255 255 / .025);
		padding: 9px 12px;
		transition: border-color 100ms ease, background-color 100ms ease;
	}
	.profile:hover { border-color: rgb(255 255 255 / .22); background: rgb(255 255 255 / .06); }
	.profile:focus-visible { outline: 2px solid white; outline-offset: 2px; }
	.avatar {
		display: grid;
		width: 38px;
		height: 38px;
		flex: none;
		place-items: center;
		border-radius: 50%;
		background: #28282d;
		color: #ff6175;
		font-size: 14px;
		font-weight: 800;
	}
	.profile small { border-radius: 999px; background: rgb(255 24 56 / .13); padding: 2px 6px; color: #ff6a7e; font-size: 9px; letter-spacing: .04em; text-transform: uppercase; }
	ul {
		display: flex;
		flex-wrap: wrap;
		gap: 16px;
		margin: auto 0 0;
		padding: 22px 0 0;
		color: #82828a;
		font-size: 11px;
		list-style: none;
	}
	li { display: flex; align-items: center; gap: 7px; }
	li i { width: 3px; height: 3px; border-radius: 50%; background: #ff1838; box-shadow: 0 0 8px #ff1838; }
	.mark {
		position: relative;
		z-index: 1;
		display: grid;
		place-items: center;
		padding-right: 26px;
		transform: rotate(2deg);
	}
	@container (max-width: 720px) {
		.welcome { grid-template-columns: minmax(0, 1fr) 170px; }
		.mark { padding-right: 14px; }
		.mark :global(img) { width: 158px !important; height: 158px !important; }
	}
	@container (max-width: 560px) {
		.welcome { grid-template-columns: 1fr; }
		.copy { padding: 28px; }
		.mark { display: none; }
		.actions { align-items: flex-start; flex-direction: column; gap: 9px; }
	}
	@container (max-width: 360px) {
		.copy { padding: 24px 20px; }
		h2 { font-size: 31px; }
		.buttons { width: 100%; }
		.google, .chrome { justify-content: center; width: 100%; }
	}
	/* Viewport fallbacks for older embedded webviews without container queries. */
	@media (max-width: 620px) {
		.welcome { grid-template-columns: 1fr; }
		.copy { padding: 28px; }
		.mark { display: none; }
	}
</style>
