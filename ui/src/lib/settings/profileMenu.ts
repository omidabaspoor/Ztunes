// The top-bar account menu. It keeps the local Ztunes profile separate from the optional YouTube
// Music identity, and exposes saved Google accounts/channels without making users hunt in Settings.
import { goto } from '$app/navigation';
import * as api from '$lib/api';
import { auth, openChannelPicker, startSignIn, toast } from '$lib/player.svelte';
import { lib } from '$lib/library.svelte';
import { openMenu, type MenuEntry, type MenuTarget } from '$lib/kit/menus';
import { goSettings, importFromSpotify, togglePrivateSession } from './actions';
import { linked, openPairing } from '$lib/devices.svelte';
import { W } from '$lib/devices';
import { DEVICE_SYNC_ENABLED } from '$lib/product';
import ChartBarIcon from 'phosphor-svelte/lib/ChartBarIcon';
import ClockCounterClockwiseIcon from 'phosphor-svelte/lib/ClockCounterClockwiseIcon';
import DownloadSimpleIcon from 'phosphor-svelte/lib/DownloadSimpleIcon';
import GearSixIcon from 'phosphor-svelte/lib/GearSixIcon';
import GoogleChromeLogoIcon from 'phosphor-svelte/lib/GoogleChromeLogoIcon';
import MonitorIcon from 'phosphor-svelte/lib/MonitorIcon';
import PlusCircleIcon from 'phosphor-svelte/lib/PlusCircleIcon';
import SignOutIcon from 'phosphor-svelte/lib/SignOutIcon';
import UserSwitchIcon from 'phosphor-svelte/lib/UserSwitchIcon';

function displayName(a: api.SavedAccount): string {
	return a.name || a.email || a.handle || 'Google account';
}

async function switchGoogle(a: api.SavedAccount) {
	if (a.active) return;
	try {
		await api.switchGoogleAccount(a.id);
		toast.success(`Switched to ${displayName(a)}`);
	} catch (error) {
		toast.error(String(error));
	}
}

export function profileMenuEntries(saved: api.SavedAccount[] = []): MenuEntry[] {
	const account = auth.account;
	const signedIn = !!account?.signedIn;
	const identity = account?.name || account?.email || account?.handle || 'YouTube Music';
	const accountItems: MenuEntry[] = saved.map((a) => ({
		label: displayName(a),
		checked: a.active,
		hint: a.email && a.email !== a.name ? a.email : undefined,
		onSelect: () => switchGoogle(a)
	}));
	accountItems.push(
		...(accountItems.length ? [{ type: 'separator' as const }] : []),
		{
			label: 'Add another Google account',
			icon: PlusCircleIcon,
			onSelect: () => startSignIn(true)
		}
	);

	return [
		{ type: 'heading', label: signedIn ? identity : 'Ztunes · Local profile' },
		...(signedIn && (account?.email || account?.handle)
			? [{
				label: account.email || account.handle || '',
				disabled: true,
				onSelect: () => {}
			} satisfies MenuEntry]
			: []),
		{ type: 'separator' },
		{ label: 'Listening stats', icon: ChartBarIcon, onSelect: () => goto('/stats') },
		{ label: 'Recently played', icon: ClockCounterClockwiseIcon, onSelect: () => goto('/history') },
		{ label: 'Import from Spotify', icon: DownloadSimpleIcon, onSelect: importFromSpotify },
		...(DEVICE_SYNC_ENABLED
			? [linked()
				? { label: W.menuLinked, icon: MonitorIcon, onSelect: () => goSettings('devices') }
				: { label: W.menuLink, icon: MonitorIcon, onSelect: () => openPairing() }]
			: []),
		{ label: 'Private session', checked: lib.privateSession.enabled, onSelect: togglePrivateSession },
		{ label: 'Settings', icon: GearSixIcon, onSelect: () => goSettings() },
		{ type: 'separator' },
		...(signedIn
			? [
				{
					type: 'sub' as const,
					label: saved.length > 1 ? 'Switch Google account' : 'Google account',
					icon: GoogleChromeLogoIcon,
					items: accountItems,
					width: 300
				},
				...(account?.canSwitch
					? [{
						label: 'Switch YouTube channel',
						icon: UserSwitchIcon,
						onSelect: () => openChannelPicker(false)
					} satisfies MenuEntry]
					: []),
				{
					label: 'Sign out of YouTube Music',
					icon: SignOutIcon,
					onSelect: () => api.signOut()
				}
			]
			: [{
				label: 'Connect YouTube Music',
				icon: GoogleChromeLogoIcon,
				onSelect: () => startSignIn()
			}])
	];
}

export async function openProfileMenu(target: MenuTarget) {
	// A MouseEvent's currentTarget is cleared after the first await, so retain the actual button.
	const anchor = target instanceof MouseEvent && target.currentTarget instanceof HTMLElement
		? target.currentTarget
		: target;
	const saved = auth.account?.signedIn
		? await api.getGoogleAccounts().catch(() => [] as api.SavedAccount[])
		: [];
	openMenu(anchor, profileMenuEntries(saved), { width: 292, align: 'end' });
}
