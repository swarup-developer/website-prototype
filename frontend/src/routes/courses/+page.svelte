<script lang="ts">
	import { api } from '$lib/api';
	import { siteConfig } from '$lib/site.config';

	let courses = $state<any[]>([]);
	let loading = $state(true);

	let coursesInit = false;
	$effect(() => {
		if (coursesInit) return;
		coursesInit = true;
		(async () => {
			try {
				courses = await api('/api/courses');
			} catch {
				courses = [];
			} finally {
				loading = false;
			}
		})();
	});
</script>

<div class="container">
	<h1>Courses</h1>
	<p class="muted" style="margin-top:-8px;">{siteConfig.pages.coursesSubtitle}</p>
	{#if loading}
		<p class="muted">Loading courses...</p>
	{:else if courses.length === 0}
		<div class="card"><p class="muted">No courses available yet. Check back soon!</p></div>
	{:else}
		<div class="grid-2">
			{#each courses as c (c.id)}
				<div class="card">
					<h2 style="margin-top: 0;"><a href={`/courses/${c.slug}`}>{c.title}</a></h2>
					<p class="muted">{c.description}</p>
					<p>
						{#if c.discountedPrice && c.discountedPrice < c.price}
							<s class="muted">₹{c.price}</s> <strong>₹{c.discountedPrice}</strong>
						{:else}
							<strong>₹{c.price}</strong>
						{/if}
					</p>
					<a href={`/courses/${c.slug}`} class="btn btn-primary btn-sm">View & Register</a>
				</div>
			{/each}
		</div>
	{/if}
</div>
