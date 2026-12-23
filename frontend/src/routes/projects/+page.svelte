<script lang="ts">
	import { api } from '$lib/api';
	import { siteConfig } from '$lib/site.config';

	let projects = $state<any[]>([]);
	let loading = $state(true);

	let projectsInit = false;
	$effect(() => {
		if (projectsInit) return;
		projectsInit = true;
		(async () => {
			try {
				projects = await api('/api/projects');
			} catch {
				projects = [];
			} finally {
				loading = false;
			}
		})();
	});
</script>

<div class="container">
	<h1>Projects</h1>
	<p class="muted" style="margin-top:-8px;">{siteConfig.pages.projectsSubtitle}</p>
	{#if loading}
		<p class="muted">Loading projects...</p>
	{:else if projects.length === 0}
		<div class="card"><p class="muted">No projects added yet. Check back soon!</p></div>
	{:else}
		<div class="grid-2">
			{#each projects as p (p.id)}
				<div class="card">
					<h2 style="margin-top: 0;"><a href={`/projects/${p.slug}`}>{p.name}</a></h2>
					<div class="muted prose" style="font-size: 14px;">{@html p.description.slice(0, 220)}</div>
					<div style="display:flex;gap:10px;margin-top:14px;">
						<a href={`/projects/${p.slug}`} class="btn btn-secondary btn-sm">View Details</a>
						{#if p.projectLink}
							<a href={p.projectLink} target="_blank" rel="noopener noreferrer" class="btn btn-primary btn-sm">Download / Visit</a>
						{/if}
					</div>
				</div>
			{/each}
		</div>
	{/if}
</div>
