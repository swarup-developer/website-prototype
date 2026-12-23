<script lang="ts">
	import { siteConfig } from '$lib/site.config';
</script>

<div class="container-narrow">
	<h1>About Me</h1>

	<section class="card">
		<p style="font-size: 17px; margin: 0;">
			Hi, I'm <strong>{siteConfig.name}</strong>. {siteConfig.about.intro}
		</p>
	</section>

	<section class="card">
		<h2>{siteConfig.about.backgroundTitle}</h2>
		<p>{siteConfig.about.backgroundBody}</p>
	</section>

	<section class="card">
		<h2>At a Glance</h2>
		<ul>
			{#each siteConfig.about.highlights as item}
				<li><strong>{item.label}:</strong> {item.value}</li>
			{/each}
		</ul>
	</section>

	<section class="card">
		<h2>Technical Skills</h2>
		<ul>
			{#each siteConfig.about.skills as skill}
				<li><strong>{skill.category}:</strong> {skill.items}</li>
			{/each}
		</ul>
	</section>

	<section class="card">
		<h2>Interests &amp; Hobbies</h2>
		<ul>
			{#each siteConfig.about.interests as interest}
				<li><strong>{interest.title}:</strong> {interest.detail}</li>
			{/each}
		</ul>
	</section>
</div>
