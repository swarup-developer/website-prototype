<script lang="ts">
	import { siteConfig } from '$lib/site.config';
	const year = new Date().getFullYear();
</script>

<div class="container-narrow">
	<h1>Accessibility Statement</h1>
	<div class="card">
		<p><strong>Effective Date:</strong> December 23, {year}</p>
		<p>Digital accessibility is at the core of <strong>{siteConfig.domain}</strong>. This website is committed to ensuring equal access for everyone, including people who rely on screen readers, keyboard navigation, and assistive technologies.</p>

		<h2>Our Commitment & Standards</h2>
		<p>We strive to conform to the <strong>Web Content Accessibility Guidelines (WCAG) 2.1 Level AA</strong> across all public pages and tools.</p>

		<h2>Accessibility Features Built Into This Site</h2>
		<ul>
			<li><strong>Skip to Main Content link</strong> at the top of every page for rapid keyboard navigation.</li>
			<li><strong>Semantic HTML landmarks</strong> (header, nav, main, article, footer) and logical heading hierarchy.</li>
			<li><strong>Full keyboard support</strong> with visible focus outlines (<code>:focus-visible</code>) on all interactive controls.</li>
			<li><strong>ARIA attributes & live regions</strong> for navigation menus, category filters, and toast notifications.</li>
			<li><strong>High-contrast color palette</strong> designed for readability across desktop and mobile devices.</li>
			<li><strong>Lightweight, fast rendering</strong> built with Rust and Svelte 5 for smooth assistive technology responsiveness.</li>
		</ul>

		<h2>Feedback & Support</h2>
		<p>If you encounter any accessibility barrier on this website — or need content in an alternative format — please let us know via our <a href="/contact">Contact page</a>. We take every accessibility report seriously and aim to respond promptly.</p>
		<p class="muted" style="font-size:13px;margin-top:20px;">© {year} {siteConfig.name}. All Rights Reserved.</p>
	</div>
</div>
