<script lang="ts">
	import { api } from '$lib/api';
	import { toastError, toastSuccess } from '$lib/toast.svelte';

	let name = $state('');
	let email = $state('');
	let submitting = $state(false);
	let doneMsg = $state('');

	async function subscribe(e: SubmitEvent) {
		e.preventDefault();
		submitting = true;
		try {
			const res = await api('/api/newsletter/subscribe', {
				method: 'POST',
				body: JSON.stringify({ name, email })
			});
			doneMsg = res.message;
			toastSuccess(res.message);
			name = '';
			email = '';
		} catch (err: any) {
			toastError(err.message || 'Could not subscribe.');
		} finally {
			submitting = false;
		}
	}
</script>

<section class="card" aria-label="Newsletter subscription" style="background:#f8fafc;">
	<h2 style="margin-top:0;">Get New Blog Updates by Email</h2>
	<p class="muted" style="margin-top:0;font-size:14px;">Subscribe to receive an email whenever a new article is published. No spam, unsubscribe anytime.</p>
	{#if doneMsg}
		<p><strong>{doneMsg}</strong></p>
	{:else}
		<form onsubmit={subscribe} style="display:flex;gap:10px;flex-wrap:wrap;align-items:end;">
			<div style="flex:1;min-width:160px;">
				<label for="nl-name" style="display:block;font-weight:600;font-size:13px;margin-bottom:4px;">Name (optional)</label>
				<input id="nl-name" class="input" type="text" placeholder="Your name" bind:value={name} />
			</div>
			<div style="flex:2;min-width:220px;">
				<label for="nl-email" style="display:block;font-weight:600;font-size:13px;margin-bottom:4px;">Email Address</label>
				<input id="nl-email" class="input" type="email" placeholder="you@example.com" bind:value={email} required />
			</div>
			<button class="btn btn-primary" type="submit" disabled={submitting}>
				{submitting ? 'Subscribing...' : 'Subscribe'}
			</button>
		</form>
	{/if}
</section>
