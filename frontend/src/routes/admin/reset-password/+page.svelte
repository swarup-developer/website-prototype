<script lang="ts">
	import { page } from '$app/stores';
	import { api } from '$lib/api';
	import { toastError, toastSuccess } from '$lib/toast.svelte';

	let newPassword = $state('');
	let confirmPassword = $state('');
	let loading = $state(false);
	let done = $state(false);
	let token = $derived($page.url.searchParams.get('token') || '');

	async function submit(e: SubmitEvent) {
		e.preventDefault();
		if (newPassword !== confirmPassword) {
			toastError('Passwords do not match.');
			return;
		}
		loading = true;
		try {
			await api('/api/auth/reset-password', {
				method: 'POST',
				body: JSON.stringify({ token, newPassword })
			});
			done = true;
			toastSuccess('Password updated! You can now log in.');
		} catch (err: any) {
			toastError(err.message || 'Invalid or expired reset link.');
		} finally {
			loading = false;
		}
	}
</script>

<div class="container-narrow" style="max-width: 440px; padding-top: 64px;">
	<div class="card">
		<h1 style="margin-top: 0; text-align: center;">Reset Password</h1>
		{#if !token}
			<p class="muted">Missing reset token. Please request a new link from <a href="/admin/forgot-password">Forgot Password</a>.</p>
		{:else if done}
			<p>Your password has been reset successfully.</p>
			<a href="/admin" class="btn btn-primary" style="width:100%;">Go to Login</a>
		{:else}
			<form onsubmit={submit}>
				<div class="field">
					<label for="rp-new">New Password (min 8 characters)</label>
					<input id="rp-new" class="input" type="password" minlength="8" bind:value={newPassword} required />
				</div>
				<div class="field">
					<label for="rp-confirm">Confirm New Password</label>
					<input id="rp-confirm" class="input" type="password" minlength="8" bind:value={confirmPassword} required />
				</div>
				<button class="btn btn-primary" style="width:100%;" type="submit" disabled={loading}>
					{loading ? 'Updating...' : 'Reset Password'}
				</button>
			</form>
		{/if}
	</div>
</div>
