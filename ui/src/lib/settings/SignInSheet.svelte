<script lang="ts">
	/**
	 * The main window's half of sign-in: a calm status card behind the dedicated Google window.
	 * Authentication stays visible and cancellable; no browser data or credentials are taken in the
	 * background. The sheet closes as soon as Ztunes has a usable YouTube Music session.
	 */
	import Modal from '$lib/kit/Modal.svelte';
	import Logo from '$lib/kit/Logo.svelte';
	import { cancelSignIn, startSignIn, ui } from '$lib/player.svelte';

	let open = $state(false);
	$effect(() => {
		open = ui.signIn.kind !== 'idle';
	});

	const stageCopy = $derived.by(() => {
		if (ui.signIn.kind !== 'waiting') return { title: '', detail: '', step: 0 };
		switch (ui.signIn.stage) {
			case 'opening':
				return { title: 'Opening secure sign-in', detail: 'Ztunes is preparing Google’s sign-in window.', step: 0 };
			case 'google':
				return { title: 'Finish with Google', detail: 'Choose your account and complete any confirmation in the window in front.', step: 0 };
			case 'verifying':
				return { title: 'Checking YouTube Music', detail: 'Google is finished. Ztunes is confirming that your Music library is ready.', step: 1 };
			case 'settling':
				return { title: 'Completing the connection', detail: 'YouTube is still activating this session. Keep the window open—Ztunes is retrying automatically.', step: 1 };
		}
	});
</script>

<!-- Bottom-left leaves the attached Google window unobscured in the centre. -->
<Modal
	bind:open
	title={ui.signIn.kind === 'failed' ? "We couldn't finish sign-in" : 'Connecting your music'}
	width={400}
	panelClass="!top-auto !bottom-6 !left-6 !translate-x-0 !translate-y-0 !border !border-white/10 !bg-[#101013]"
	onClose={cancelSignIn}
>
	<div class="flex gap-4">
		<div class="relative mt-0.5 size-11 shrink-0">
			<Logo size={44} glow />
			{#if ui.signIn.kind !== 'failed'}
				<span class="absolute -right-1 -bottom-1 size-3 animate-pulse rounded-full border-2 border-[#101013] bg-accent"></span>
			{/if}
		</div>
		<div class="min-w-0">
			{#if ui.signIn.kind === 'failed'}
				<p class="text-sm font-bold text-white">Nothing in your library was changed.</p>
				<p class="mt-1 text-sm leading-5 text-text-subdued">The temporary sign-in window can be reopened safely.</p>
				<p class="mt-3 rounded-lg border border-white/8 bg-white/[0.035] px-3 py-2.5 text-sm leading-5 text-white">{ui.signIn.message}</p>
			{:else}
				<div class="flex items-center gap-2">
					<span class="size-3.5 animate-spin rounded-full border-2 border-white/20 border-t-accent" aria-hidden="true"></span>
					<p class="text-sm font-bold text-white">{stageCopy.title}</p>
				</div>
				<p class="mt-2 text-sm leading-5 text-text-subdued">{stageCopy.detail}</p>
				<div class="mt-4 flex items-center gap-2" aria-label="Sign-in progress">
					<span class="h-1.5 flex-1 rounded-full {stageCopy.step >= 0 ? 'bg-accent' : 'bg-white/12'}"></span>
					<span class="h-1.5 flex-1 rounded-full {stageCopy.step >= 1 ? 'bg-accent' : 'bg-white/12'}"></span>
					<span class="h-1.5 flex-1 rounded-full bg-white/12"></span>
				</div>
				<div class="mt-2 flex justify-between text-[10px] font-semibold tracking-wide text-text-dim uppercase">
					<span>Google</span><span>Verify</span><span>Ready</span>
				</div>
				<p class="mt-3 text-[11px] leading-4 text-text-dim">Your password stays with Google. Ztunes only keeps the YouTube session you approve.</p>
			{/if}
		</div>
	</div>
	{#snippet footer()}
		{#if ui.signIn.kind === 'failed'}
			<button class="btn-outline" onclick={cancelSignIn}>Close</button>
			<button class="btn-accent" onclick={() => startSignIn()}>Try again</button>
		{:else}
			<button class="btn-outline" onclick={cancelSignIn}>Cancel</button>
			<button class="btn-accent" onclick={() => startSignIn()}>
				{ui.signIn.kind === 'waiting' && ui.signIn.stage === 'opening' ? 'Open sign-in window' : 'Bring window forward'}
			</button>
		{/if}
	{/snippet}
</Modal>
