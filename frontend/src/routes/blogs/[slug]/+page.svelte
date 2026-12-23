<script lang="ts">
	import { page } from '$app/stores';
	import { api, formatDate } from '$lib/api';
	import NewsletterBox from '$lib/NewsletterBox.svelte';
	import { toastError, toastSuccess } from '$lib/toast.svelte';

	let blog = $state<any>(null);
	let related = $state<any[]>([]);
	let adjacent = $state<{ prev: any; next: any }>({ prev: null, next: null });
	let loading = $state(true);
	let error = $state('');
	let progress = $state(0);

	async function loadSlug(slug: string, signal: AbortSignal) {
		loading = true;
		error = '';
		related = [];
		adjacent = { prev: null, next: null };
		const path = `/api/public/blogs/${slug}`;
		try {
			const article = await api(path, { signal });
			if (signal.aborted) return;
			blog = article;
		} catch (err: any) {
			if (signal.aborted) return;
			error = err.message || 'Blog post not found.';
			blog = null;
			return;
		} finally {
			if (!signal.aborted) loading = false;
		}

		// Navigation is optional. A failed recommendation must never hide the article.
		api(path + '/related', { signal }).then(rows => {
			if (!signal.aborted && Array.isArray(rows)) related = rows;
		}).catch(() => {});
		api(path + '/adjacent', { signal }).then(links => {
			if (!signal.aborted && links) adjacent = links;
		}).catch(() => {});
	}

	function handleScroll() {
		const doc = document.documentElement;
		const total = doc.scrollHeight - doc.clientHeight;
		progress = total > 0 ? Math.min(100, Math.round((window.scrollY / total) * 100)) : 0;
	}

	$effect(() => {
		window.addEventListener('scroll', handleScroll, { passive: true });
		return () => window.removeEventListener('scroll', handleScroll);
	});

	$effect(() => {
		const slug = $page.params.slug;
		if (slug) {
			const controller = new AbortController();
			void loadSlug(slug, controller.signal);
			return () => controller.abort();
		}
	});

	async function sendFeedback(isLiked: boolean) {
		if (!blog) return;
		try {
			const res = await api(`/api/blogs/${blog.id}/feedback`, {
				method: 'POST',
				body: JSON.stringify({ isLiked })
			});
			blog.likes = res.likes;
			blog.dislikes = res.dislikes;
			toastSuccess('Thanks for your feedback!');
		} catch (err: any) {
			toastError(err.message);
		}
	}

	async function copyLink() {
		try {
			await navigator.clipboard.writeText(window.location.href);
			toastSuccess('Article link copied!');
		} catch {
			toastError('Could not copy link.');
		}
	}
</script>

<div class="progress-bar" style="width: {progress}%" aria-hidden="true"></div>

<div class="container-narrow">
	<p><a href="/blogs">← Back to Blogs</a></p>

	{#if loading}
		<p class="muted">Loading article...</p>
	{:else if error || !blog}
		<div class="card"><h1>Not Found</h1><p class="muted">{error || 'Article not found.'}</p></div>
	{:else}
		<article class="card">
			<h1 style="margin-top: 0;">{blog.title}</h1>
			<p class="muted" style="font-size: 14px;">
				By <strong>{blog.authorName}</strong> · {formatDate(blog.publishedAt || blog.createdAt)} · {blog.wordCount} words · {blog.readingTime} min read
			</p>
			<div style="display:flex;gap:6px;flex-wrap:wrap;margin:10px 0 18px;">
				{#each blog.categories || [] as c}
					<span class="badge badge-approved">{c}</span>
				{/each}
				{#each blog.tags || [] as t}
					<span class="badge badge-draft">#{t}</span>
				{/each}
			</div>

			<div class="prose" style="margin-top: 20px;">
				{@html blog.content}
			</div>

			<hr style="border:0;border-top:1px solid var(--border);margin:28px 0;" />

			<div style="display:flex;justify-content:space-between;align-items:center;gap:12px;flex-wrap:wrap;">
				<div style="display:flex;align-items:center;gap:10px;flex-wrap:wrap;">
					<strong>Was this helpful?</strong>
					<button class="btn btn-secondary btn-sm" onclick={() => sendFeedback(true)}>👍 Yes ({blog.likes ?? 0})</button>
					<button class="btn btn-secondary btn-sm" onclick={() => sendFeedback(false)}>👎 No ({blog.dislikes ?? 0})</button>
				</div>
				<div style="display:flex;align-items:center;gap:8px;flex-wrap:wrap;">
					<button class="btn btn-secondary btn-sm" onclick={copyLink}>Copy Link</button>
					<a class="btn btn-secondary btn-sm" target="_blank" rel="noopener noreferrer" href={`https://x.com/intent/tweet?text=${encodeURIComponent(blog.title)}&url=${encodeURIComponent(typeof window !== 'undefined' ? window.location.href : '')}`}>Share on X</a>
					<a class="btn btn-secondary btn-sm" target="_blank" rel="noopener noreferrer" href={`https://www.linkedin.com/sharing/share-offsite/?url=${encodeURIComponent(typeof window !== 'undefined' ? window.location.href : '')}`}>LinkedIn</a>
				</div>
			</div>
		</article>

		{#if adjacent.prev || adjacent.next}
			<nav class="grid-2" aria-label="Article navigation" style="margin-bottom:20px;">
				<div class="card" style="margin:0;">
					{#if adjacent.prev}
						<span class="muted" style="font-size:12px;">← Previous Article</span><br />
						<a href={`/blogs/${adjacent.prev.slug}`}><strong>{adjacent.prev.title}</strong></a>
					{:else}
						<span class="muted">No previous article</span>
					{/if}
				</div>
				<div class="card" style="margin:0;text-align:right;">
					{#if adjacent.next}
						<span class="muted" style="font-size:12px;">Next Article →</span><br />
						<a href={`/blogs/${adjacent.next.slug}`}><strong>{adjacent.next.title}</strong></a>
					{:else}
						<span class="muted">No newer article</span>
					{/if}
				</div>
			</nav>
		{/if}

		{#if related.length > 0}
			<section>
				<h2>Related Articles</h2>
				<div class="grid-3">
					{#each related as r (r.id)}
						<div class="card">
							<h3 style="margin-top:0;font-size:16px;"><a href={`/blogs/${r.slug}`}>{r.title}</a></h3>
							<p class="muted" style="font-size:12px;margin:0;">{r.readingTime} min read · {formatDate(r.publishedAt || r.createdAt)}</p>
						</div>
					{/each}
				</div>
			</section>
		{/if}

		<div style="margin-top:24px;">
			<NewsletterBox />
		</div>
	{/if}
</div>

<style>
	.progress-bar {
		position: fixed;
		top: 0;
		left: 0;
		height: 3px;
		background: var(--primary);
		z-index: 1000;
		transition: width 0.08s linear;
	}
</style>
