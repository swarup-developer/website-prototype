<script lang="ts">
	import { page } from '$app/stores';
	import { api } from '$lib/api';

	let project = $state<any>(null);
	let loading = $state(true);

	$effect(() => {
		const slug = $page.params.slug;
		if (!slug) return;
		loading = true;
		(async () => {
			try {
				project = await api(`/api/projects/${slug}`);
			} catch {
				project = null;
			} finally {
				loading = false;
			}
		})();
	});
</script>

<div class="container-narrow">
	<p><a href="/projects">← Back to Projects</a></p>
	{#if loading}
		<p class="muted">Loading...</p>
	{:else if !project}
		<div class="card"><h1>Project not found</h1></div>
	{:else}
		<div class="card">
			<h1 style="margin-top: 0;">{project.name}</h1>
			<div class="prose">{@html project.description}</div>
			{#if project.projectLink}
				<p style="margin-top: 20px;">
					<a href={project.projectLink} target="_blank" rel="noopener noreferrer" class="btn btn-primary">Open / Download Project</a>
				</p>
			{/if}
		</div>
	{/if}
</div>
