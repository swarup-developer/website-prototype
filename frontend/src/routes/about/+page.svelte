<script lang="ts">
	// Replace this template content with your own story, skills, education, and hobbies.
	const highlights = [
		{ label: 'Focus', value: 'Full-stack web development, automation, and accessible software' },
		{ label: 'Backend', value: 'Rust (Axum), SQLite, REST APIs' },
		{ label: 'Frontend', value: 'Svelte 5, SvelteKit, TypeScript, CSS' },
		{ label: 'Accessibility', value: 'Keyboard navigation, semantic HTML, and screen-reader-friendly UI' }
	];
</script>

<div class="container-narrow">
	<h1>About Me</h1>

	<section class="card">
		<p style="font-size: 17px; margin: 0;">
			Hi, I'm <strong>Your Name</strong>, a software developer passionate about building fast, practical, and accessible digital products. Replace this paragraph in <code>frontend/src/routes/about/+page.svelte</code> with your own introduction.
		</p>
	</section>

	<section class="card">
		<h2>Background &amp; Education</h2>
		<p>
			Share your journey here — what got you into technology, where you studied or worked, and what kind of problems you enjoy solving.
		</p>
	</section>

	<section class="card">
		<h2>At a Glance</h2>
		<ul>
			{#each highlights as item}
				<li><strong>{item.label}:</strong> {item.value}</li>
			{/each}
		</ul>
	</section>

	<section class="card">
		<h2>Technical Skills</h2>
		<ul>
			<li><strong>Programming Languages:</strong> Rust, Python, JavaScript, TypeScript</li>
			<li><strong>Web Development:</strong> Svelte 5, SvelteKit, Axum, HTML, CSS</li>
			<li><strong>Databases &amp; Infrastructure:</strong> SQLite, Linux, Caddy/Nginx, Cloud Hosting</li>
			<li><strong>Other Tools:</strong> Git, GitHub Actions, Automated Testing</li>
		</ul>
	</section>

	<section class="card">
		<h2>Interests &amp; Hobbies</h2>
		<ul>
			<li><strong>Reading &amp; Learning:</strong> Exploring new ideas, books, and tutorials.</li>
			<li><strong>Open Source:</strong> Contributing to community tools and accessible projects.</li>
			<li><strong>Creative Projects:</strong> Add your own hobbies, music, games, or interests here.</li>
		</ul>
	</section>
</div>
