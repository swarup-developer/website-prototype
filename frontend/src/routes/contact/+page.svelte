<script lang="ts">
	import { api } from '$lib/api';
	import { siteConfig } from '$lib/site.config';
	import { toastError, toastSuccess } from '$lib/toast.svelte';

	let name = $state('');
	let email = $state('');
	let subject = $state('');
	let message = $state('');
	let submitting = $state(false);
	let sent = $state(false);

	async function handleSubmit(e: SubmitEvent) {
		e.preventDefault();
		submitting = true;
		try {
			await api('/api/contact', {
				method: 'POST',
				body: JSON.stringify({ name, email, subject, message })
			});
			toastSuccess('Message sent successfully!');
			sent = true;
			name = '';
			email = '';
			subject = '';
			message = '';
		} catch (err: any) {
			toastError(err.message || 'Failed to send message.');
		} finally {
			submitting = false;
		}
	}
</script>

<div class="container-narrow">
	<h1>Contact Me</h1>
	<p class="muted" style="margin-top:-8px;">{siteConfig.pages.contactSubtitle}</p>
	<div class="card">
		{#if sent}
			<p><strong>Thank you!</strong> {siteConfig.pages.contactSuccess}</p>
			<button class="btn btn-secondary" onclick={() => (sent = false)}>Send another message</button>
		{:else}
			<form onsubmit={handleSubmit}>
				<div class="field">
					<label for="contact-name">Your Name</label>
					<input id="contact-name" class="input" type="text" bind:value={name} required />
				</div>
				<div class="field">
					<label for="contact-email">Your Email</label>
					<input id="contact-email" class="input" type="email" bind:value={email} required />
				</div>
				<div class="field">
					<label for="contact-subject">Subject</label>
					<input id="contact-subject" class="input" type="text" bind:value={subject} />
				</div>
				<div class="field">
					<label for="contact-message">Message</label>
					<textarea id="contact-message" class="textarea" bind:value={message} required></textarea>
				</div>
				<button class="btn btn-primary" type="submit" disabled={submitting}>
					{submitting ? 'Sending...' : 'Send Message'}
				</button>
			</form>
		{/if}
	</div>
</div>
