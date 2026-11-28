<script lang="ts">
	/**
	 * Official Ztunes mark supplied by the product owner. The raster master is intentionally used
	 * instead of redrawing the folded ribbon/music-note geometry as a generic SVG.
	 */
	let {
		size = 32,
		class: className = '',
		glow = false
	}: { size?: number; class?: string; glow?: boolean } = $props();
</script>

<img
	src="/brand/ztunes-mark.png"
	alt=""
	aria-hidden="true"
	width={size}
	height={size}
	class="ztunes-mark {glow ? 'ztunes-mark-glow' : ''} {className}"
	style="width:{size}px;height:{size}px"
/>

<style>
	.ztunes-mark {
		display: block;
		flex-shrink: 0;
		object-fit: contain;
	}
	.ztunes-mark-glow {
		filter: drop-shadow(0 0 12px rgb(255 20 45 / 0.32));
	}
</style>
