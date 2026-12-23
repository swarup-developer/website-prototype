<script lang="ts">
	import { api, formatDate } from '$lib/api';

	let greeting = $state<{
		greeting: string;
		emoji: string;
		date: string;
		festival?: { name: string; emoji: string; daysAway: number; message: string; banner: string };
	} | null>(null);
	let tip = $state<{ category: string; tip: string; date: string } | null>(null);
	let tipLoading = $state(false);
	let topBlogs = $state<any[]>([]);
	let blogsLoading = $state(true);

	async function loadTip(random = false) {
		tipLoading = true;
		try {
			tip = await api(random ? '/api/tip-of-the-day?random=1' : '/api/tip-of-the-day');
		} catch {
			tip = null;
		} finally {
			tipLoading = false;
		}
	}

	let homeInit = false;
	$effect(() => {
		if (homeInit) return;
		homeInit = true;
		(async () => {
			try {
				const [g, t, b] = await Promise.all([
					api('/api/greeting'),
					api('/api/tip-of-the-day'),
					api('/api/public/blogs?sort=top&limit=5')
				]);
				greeting = g;
				tip = t;
				topBlogs = Array.isArray(b) ? b : [];
			} catch {
				// fallback cleanly
			} finally {
				blogsLoading = false;
			}
		})();
	});
</script>

{#if greeting?.festival?.banner}
	<div class="festival-banner" role="region" aria-label="Upcoming festival greeting">
		<div class="container" style="padding-top:10px;padding-bottom:10px;">
			<strong>{greeting.festival.banner}</strong>
		</div>
	</div>
{/if}

<section class="hero">
	{#if greeting}
		<p class="hero-greeting" aria-live="polite">{greeting.emoji} {greeting.greeting}!</p>
	{/if}
	<h1>Your Name</h1>
	<p><strong>Software Developer | Accessibility Advocate</strong></p>
	<p>
		Building useful, practical, and accessible software that helps make the digital world easier to navigate for everyone.
	</p>
	<div style="display:flex;gap:12px;justify-content:center;flex-wrap:wrap;margin-top:12px;">
		<a href="/blogs" class="btn btn-secondary">Read My Blog →</a>
		<a href="/projects" class="btn btn-ghost">Explore Projects</a>
	</div>
</section>

<div class="container">
	<div class="grid-2" style="margin-top: 24px; align-items: stretch;">
		<section class="card" aria-label="Tip of the Day" style="margin-bottom:0;display:flex;flex-direction:column;justify-content:space-between;">
			<div>
				<div style="display:flex;justify-content:space-between;align-items:center;gap:8px;flex-wrap:wrap;margin-bottom:8px;">
					<h2 style="margin:0;font-size:20px;">💡 Tip of the Day</h2>
					{#if tip?.category}
						<span class="badge badge-approved">{tip.category}</span>
					{/if}
				</div>
				{#if tip}
					<p style="font-size:16px;color:#1e293b;margin:8px 0 0;">{tip.tip}</p>
				{:else}
					<p class="muted">Loading today's tip...</p>
				{/if}
			</div>
			<div style="margin-top:16px;">
				<button type="button" class="btn btn-secondary btn-sm" onclick={() => loadTip(true)} disabled={tipLoading}>
					{tipLoading ? 'Loading...' : '↻ Another Tip'}
				</button>
			</div>
		</section>

		<section class="card" style="margin-bottom:0;">
			<h2 style="margin-top:0;font-size:20px;">Welcome to My Website</h2>
			<p class="muted" style="font-size: 15px; margin: 0;">
				I am a developer who loves writing code and building applications. My focus is on creating simple, accessible tools that solve real-world problems and work smoothly for everyone.
			</p>
			{#if greeting?.date}
				<p class="muted" style="font-size:13px;margin:14px 0 0;">Today: <strong>{greeting.date}</strong></p>
			{/if}
		</section>
	</div>

	<section style="margin-top: 32px;" aria-label="Top 5 Recent Blog Posts">
		<div style="display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap;gap:8px;margin-bottom:16px;">
			<h2 style="margin:0;">Top 5 Blog Posts</h2>
			<a href="/blogs" class="btn btn-secondary btn-sm">View All Blogs →</a>
		</div>
		{#if blogsLoading}
			<div class="card"><p class="muted" style="margin:0;">Loading top posts...</p></div>
		{:else if topBlogs.length === 0}
			<div class="card"><p class="muted" style="margin:0;">No blog posts published yet. Check back soon!</p></div>
		{:else}
			<div class="top-blogs-grid">
				{#each topBlogs as post, i (post.id || post.slug)}
					<article class="card" style="margin-bottom:0;display:flex;flex-direction:column;justify-content:space-between;">
						<div>
							<div style="display:flex;justify-content:space-between;align-items:center;margin-bottom:6px;">
								<span class="badge badge-draft">#{i + 1}</span>
								<span class="muted" style="font-size:12px;">{formatDate(post.publishedAt || post.createdAt)}</span>
							</div>
							<h3 style="margin:0 0 8px;font-size:17px;">
								<a href={`/blogs/${post.slug}`}>{post.title}</a>
							</h3>
							{#if post.excerpt}
								<p class="muted" style="font-size:13px;margin:0 0 10px;">{post.excerpt}</p>
							{/if}
						</div>
						<div style="display:flex;justify-content:space-between;align-items:center;">
							<a href={`/blogs/${post.slug}`} class="btn btn-secondary btn-sm">Read →</a>
							{#if (post.likes || 0) > 0}
								<span class="muted" style="font-size:13px;">👍 {post.likes}</span>
							{/if}
						</div>
					</article>
				{/each}
			</div>
		{/if}
	</section>

	<h2 style="text-align: center; margin: 40px 0 20px;">What I Do</h2>
	<div class="grid-3">
		<div class="card">
			<h3>Web Development</h3>
			<p class="muted">Creating fast, accessible, and responsive websites powered by Rust, Svelte 5, and SQLite.</p>
		</div>
		<div class="card">
			<h3>System Automation</h3>
			<p class="muted">Writing scripts and utilities to handle repetitive tasks, clean up system workflows, and make things run efficiently.</p>
		</div>
		<div class="card">
			<h3>Accessibility &amp; UX</h3>
			<p class="muted">Designing inclusive software with clean semantics, keyboard navigation, and screen-reader-friendly interfaces.</p>
		</div>
	</div>

	<section class="card" style="text-align: center; margin-top: 12px;">
		<h2>Let's Connect</h2>
		<p class="muted">
			If you have a project in mind, want to collaborate, or just want to say hello, feel free to reach out.
		</p>
		<a href="/contact" class="btn btn-primary">Get In Touch</a>
	</section>
</div>

<style>
	.festival-banner {
		background: linear-gradient(90deg, #0f172a 0%, #1e3a8a 50%, #0f172a 100%);
		color: #f8fafc;
		text-align: center;
		font-size: 14px;
	}
	.hero-greeting {
		display: inline-block;
		background: rgba(255, 255, 255, 0.16);
		padding: 6px 16px;
		border-radius: 999px;
		font-size: 15px;
		font-weight: 600;
		margin-bottom: 14px;
	}
	.btn-ghost {
		background: rgba(255, 255, 255, 0.14);
		color: #fff;
		border: 1px solid rgba(255, 255, 255, 0.45);
	}
	.btn-ghost:hover {
		background: rgba(255, 255, 255, 0.25);
	}
	.top-blogs-grid {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(280px, 1fr));
		gap: 16px;
	}
</style>
