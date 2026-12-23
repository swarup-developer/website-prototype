<script lang="ts">
	import { api, formatDate } from '$lib/api';
	import { siteConfig } from '$lib/site.config';
	import NewsletterBox from '$lib/NewsletterBox.svelte';

	let articles = $state<any[]>([]);
	let categories = $state<string[]>([]);
	let trendingTags = $state<string[]>([]);
	let selectedCat = $state('all');
	let selectedTag = $state('all');
	let search = $state('');
	let loading = $state(true);

	let failed = $state(false);
	let blogs = $derived.by(() => {
		const term = search.trim().toLowerCase();
		return articles.filter(post =>
			(selectedCat === 'all' || post.categories.some((c: string) => c.toLowerCase() === selectedCat.toLowerCase())) &&
			(selectedTag === 'all' || post.tags.some((t: string) => t.trim().toLowerCase() === selectedTag.toLowerCase())) &&
			(!term || post.title.toLowerCase().includes(term) || post.content.toLowerCase().includes(term))
		);
	});

	async function load() {
		loading = true;
		failed = false;
		try {
			articles = await api('/api/public/blogs');
		} catch {
			failed = true;
		} finally {
			loading = false;
		}
	}

	$effect(() => {
		void load();
		api('/api/blogs/categories').then(cats => { if (Array.isArray(cats)) categories = cats; }).catch(() => {});
		api('/api/blogs/trending-tags').then(tags => { if (Array.isArray(tags)) trendingTags = tags; }).catch(() => {});
	});
</script>

<div class="container">
	<div style="display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap;gap:12px;margin-bottom:12px;">
		<div>
			<h1 style="margin:0;">Blogs</h1>
			<p class="muted" style="margin:4px 0 0;">{siteConfig.pages.blogsSubtitle}</p>
		</div>
		<a href="/api/rss.xml" target="_blank" class="btn btn-secondary btn-sm" aria-label="Subscribe via RSS Feed">RSS Feed</a>
	</div>

	<div class="card">
		<div style="display:grid;grid-template-columns:2fr 1fr 1fr;gap:12px;align-items:end;" class="filter-grid">
			<div class="field" style="margin:0;">
				<label for="blog-search">Search Articles</label>
				<input id="blog-search" class="input" type="search" placeholder="Search by title or content..." bind:value={search} />
			</div>
			<div class="field" style="margin:0;">
				<label for="blog-cat">Category</label>
				<select id="blog-cat" class="select" bind:value={selectedCat}>
					<option value="all">All Categories</option>
					{#each categories as cat}
						<option value={cat}>{cat}</option>
					{/each}
				</select>
			</div>
			<div class="field" style="margin:0;">
				<label for="blog-tag">Tag</label>
				<select id="blog-tag" class="select" bind:value={selectedTag}>
					<option value="all">All Tags</option>
					{#each trendingTags as tag}
						<option value={tag}>#{tag}</option>
					{/each}
				</select>
			</div>
		</div>
	</div>

	{#if loading}
		<p class="muted">Loading blogs...</p>
	{:else if failed}
		<p role="alert">Couldn’t load posts.</p>
		<button class="btn btn-secondary" onclick={load}>Try again</button>
	{:else if blogs.length === 0}
		<div class="card">
			<p class="muted">No blog posts match your filter yet. Check back soon!</p>
		</div>
	{:else}
		<p class="muted" style="font-size:13px;margin-bottom:12px;">Showing {blogs.length} article{blogs.length === 1 ? '' : 's'}</p>
		<div class="grid-2">
			{#each blogs as blog (blog.id)}
				<article class="card" style="display:flex;flex-direction:column;justify-content:space-between;">
					<div>
						<h2 style="margin-top: 0; margin-bottom: 6px;">
							<a href={`/blogs/${blog.slug}`}>{blog.title}</a>
						</h2>
						<p class="muted" style="font-size: 13px; margin: 0 0 10px;">
							By {blog.authorName} · {formatDate(blog.publishedAt || blog.createdAt)} · {blog.readingTime} min read · {blog.wordCount} words
						</p>
						{#if blog.excerpt}
							<p style="font-size:14px;color:#334155;margin:0 0 12px;">{blog.excerpt}</p>
						{/if}
						<div style="display:flex;gap:6px;flex-wrap:wrap;margin-bottom:10px;">
							{#each blog.categories || [] as c}
								<span class="badge badge-approved">{c}</span>
							{/each}
							{#each (blog.tags || []).slice(0, 3) as t}
								<span class="badge badge-draft">#{t}</span>
							{/each}
						</div>
					</div>
					<div style="display:flex;justify-content:space-between;align-items:center;margin-top:8px;">
						<a href={`/blogs/${blog.slug}`} class="btn btn-secondary btn-sm">Read Article →</a>
						{#if (blog.likes || 0) > 0}
							<span class="muted" style="font-size:13px;">👍 {blog.likes}</span>
						{/if}
					</div>
				</article>
			{/each}
		</div>
	{/if}

	<div style="margin-top:24px;">
		<NewsletterBox />
	</div>
</div>

<style>
	@media (max-width: 720px) {
		.filter-grid {
			grid-template-columns: 1fr !important;
		}
	}
</style>
