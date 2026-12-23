<script lang="ts">
	import { api } from '$lib/api';
	import { toastError, toastSuccess } from '$lib/toast.svelte';

	let email = $state('');
	let loading = $state(false);
	let doneMsg = $state('');

	async function submit(e: SubmitEvent) {
		e.preventDefault();
		loading = true;
		try {
			const res = await api('/api/auth/forgot-password', {
				method: 'POST',
				body: JSON.stringify({ email })
			});
			doneMsg = res.message;
			toastSuccess('Reset link request processed.');
		} catch (err: any) {
			toastError(err.message || 'Failed to request reset link.');
		} finally {
			loading = false;
		}
	}
</script>

<div class="container-narrow" style="max-width: 440px; padding-top: 64px;">
	<div class="card">
		<h1 style="margin-top: 0; text-align: center;">Forgot Password</h1>
		{#if doneMsg}
			<p>{doneMsg}</p>
			<a href="/admin" class="btn btn-secondary" style="width:100%;">Back to Login</a>
		{:else}
			<p class="muted" style="font-size:14px;">Enter your admin email to receive a temporary 30-minute reset link.</p>
			<form onsubmit={submit}>
				<div class="field">
					<label for="fp-email">Email</label>
					<input id="fp-email" class="input" type="email" bind:value={email} required />
				</div>
				<button class="btn btn-primary" style="width:100%;" type="submit" disabled={loading}>
					{loading ? 'Sending...' : 'Send Reset Link'}
				</button>
			</form>
			<p style="text-align:center;margin-top:16px;font-size:14px;"><a href="/admin">Back to Login</a></p>
		{/if}
	</div>
</div>
