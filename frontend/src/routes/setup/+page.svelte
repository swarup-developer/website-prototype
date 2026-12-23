<script lang="ts">
	import { page } from '$app/stores';
	import { goto } from '$app/navigation';
	import { api } from '$lib/api';
	import { siteConfig } from '$lib/site.config';
	import { toastError, toastSuccess } from '$lib/toast.svelte';

	let token = $derived($page.url.searchParams.get('token') || '');
	let checking = $state(true);
	let available = $state(false);
	let unavailableReason = $state('');

	let displayName = $state(siteConfig.name);
	let email = $state('');
	let password = $state('');
	let confirmPassword = $state('');
	let siteName = $state(siteConfig.name);
	let replyEmail = $state(siteConfig.email);
	let submitting = $state(false);

	let verifiedOnce = false;
	$effect(() => {
		if (verifiedOnce) return;
		verifiedOnce = true;
		const urlToken = new URLSearchParams(window.location.search).get('token') || token;
		(async () => {
			try {
				const res = await fetch(`/api/setup/status?token=${encodeURIComponent(urlToken)}`);
				const data = await res.json();
				if (res.ok && data.available) {
					available = true;
				} else {
					available = false;
					unavailableReason = data.reason || 'This setup link is permanently deactivated.';
				}
			} catch {
				available = false;
				unavailableReason = 'Unable to verify setup status.';
			} finally {
				checking = false;
			}
		})();
	});

	async function completeSetup(e: SubmitEvent) {
		e.preventDefault();
		if (password !== confirmPassword) {
			toastError('Passwords do not match.');
			return;
		}
		submitting = true;
		try {
			const res = await api('/api/setup/complete', {
				method: 'POST',
				body: JSON.stringify({ token, email, displayName, password, siteName, replyEmail })
			});
			toastSuccess(res.message);
			goto(res.redirect || '/admin/dashboard', { invalidateAll: true });
		} catch (err: any) {
			toastError(err.message || 'Setup failed.');
			available = false;
			unavailableReason = err.message || 'This setup link is no longer available.';
		} finally {
			submitting = false;
		}
	}
</script>

<div class="container-narrow" style="max-width: 520px; padding-top: 48px;">
	<div class="card">
		{#if checking}
			<p class="muted" style="text-align:center;">Verifying one-time setup link...</p>
		{:else if !available}
			<h1 style="margin-top:0;text-align:center;">Setup Unavailable</h1>
			<p style="text-align:center;">{unavailableReason}</p>
			<p class="muted" style="text-align:center;font-size:14px;">For security, the initial setup link permanently self-destructs after use and can never be reopened.</p>
			<div style="text-align:center;margin-top:16px;">
				<a href="/" class="btn btn-primary">Go to Website</a>
			</div>
		{:else}
			<h1 style="margin-top:0;text-align:center;">One-Time Site Setup</h1>
			<p class="muted" style="font-size:14px;text-align:center;">
				Create your administrator account below. Once submitted, this setup link will be <strong>permanently deactivated forever</strong>.
			</p>
			<form onsubmit={completeSetup}>
				<div class="field">
					<label for="s-name">Your Display Name</label>
					<input id="s-name" class="input" type="text" bind:value={displayName} required />
				</div>
				<div class="field">
					<label for="s-email">Admin Email</label>
					<input id="s-email" class="input" type="email" autocomplete="email" bind:value={email} required />
				</div>
				<div class="field">
					<label for="s-pw">Admin Password (min 8 characters)</label>
					<input id="s-pw" class="input" type="password" minlength="8" autocomplete="new-password" bind:value={password} required />
				</div>
				<div class="field">
					<label for="s-pw2">Confirm Password</label>
					<input id="s-pw2" class="input" type="password" minlength="8" autocomplete="new-password" bind:value={confirmPassword} required />
				</div>
				<hr style="border:0;border-top:1px solid var(--border);margin:18px 0;" />
				<div class="field">
					<label for="s-site">Website Display Name</label>
					<input id="s-site" class="input" type="text" bind:value={siteName} />
				</div>
				<div class="field">
					<label for="s-reply">Public Reply Email</label>
					<input id="s-reply" class="input" type="email" bind:value={replyEmail} />
				</div>
				<button class="btn btn-primary" style="width:100%;" type="submit" disabled={submitting}>
					{submitting ? 'Completing Setup...' : 'Create Admin & Lock Setup Forever'}
				</button>
			</form>
		{/if}
	</div>
</div>
