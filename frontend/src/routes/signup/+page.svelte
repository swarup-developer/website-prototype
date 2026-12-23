<script lang="ts">
	import { goto } from '$app/navigation';
	import { api } from '$lib/api';
	import { siteConfig } from '$lib/site.config';
	import { toastError, toastSuccess } from '$lib/toast.svelte';

	let displayName = $state('');
	let email = $state('');
	let password = $state('');
	let confirmPassword = $state('');
	let loading = $state(false);
	let googleConfigured = $state(false);
	let supabaseConfigured = $state(false);

	let signupInit = false;
	$effect(() => {
		if (signupInit) return;
		signupInit = true;
		(async () => {
			try {
				const [gs, ss] = await Promise.all([
					api('/api/auth/google/status'),
					api('/api/auth/supabase/status')
				]);
				googleConfigured = !!gs.configured;
				supabaseConfigured = !!ss.configured;
			} catch {
				googleConfigured = false;
				supabaseConfigured = false;
			}
		})();
	});

	async function handleSignUp(e: SubmitEvent) {
		e.preventDefault();
		if (password !== confirmPassword) {
			toastError('Passwords do not match.');
			return;
		}
		loading = true;
		try {
			await api('/api/auth/register', {
				method: 'POST',
				body: JSON.stringify({ displayName, email, password })
			});
			toastSuccess('Account created! Welcome.');
			goto('/', { invalidateAll: true });
		} catch (err: any) {
			toastError(err.message || 'Could not create account.');
		} finally {
			loading = false;
		}
	}
</script>

<div class="container-narrow" style="max-width: 440px; padding-top: 48px;">
	<div class="card">
		<h1 style="margin-top:0;text-align:center;">Create Account</h1>
		<p class="muted" style="text-align:center;font-size:14px;">{siteConfig.pages.signupSubtitle}</p>

		{#if supabaseConfigured}
			<a data-sveltekit-reload href="/api/auth/supabase/google" class="btn btn-secondary" style="width:100%;margin-bottom:16px;">
				Sign up with Google
			</a>
			<div style="text-align:center;margin-bottom:16px;" class="muted">— or use email —</div>
		{:else if googleConfigured}
			<a data-sveltekit-reload href="/api/auth/google" class="btn btn-secondary" style="width:100%;margin-bottom:16px;">
				Sign up with Google
			</a>
			<div style="text-align:center;margin-bottom:16px;" class="muted">— or use email —</div>
		{/if}

		<form onsubmit={handleSignUp}>
			<div class="field">
				<label for="su-name">Display Name</label>
				<input id="su-name" class="input" type="text" autocomplete="name" bind:value={displayName} required />
			</div>
			<div class="field">
				<label for="su-email">Email</label>
				<input id="su-email" class="input" type="email" autocomplete="email" bind:value={email} required />
			</div>
			<div class="field">
				<label for="su-pw">Password (min 8 characters)</label>
				<input id="su-pw" class="input" type="password" minlength="8" autocomplete="new-password" bind:value={password} required />
			</div>
			<div class="field">
				<label for="su-pw2">Confirm Password</label>
				<input id="su-pw2" class="input" type="password" minlength="8" autocomplete="new-password" bind:value={confirmPassword} required />
			</div>
			<button class="btn btn-primary" style="width:100%;" type="submit" disabled={loading}>
				{loading ? 'Creating Account...' : 'Create Account'}
			</button>
		</form>

		<p style="text-align:center;margin-top:16px;font-size:14px;">
			Already have an account? <a href="/login">Sign In</a>
		</p>
		<p class="muted" style="text-align:center;font-size:12px;">
			By creating an account, you agree to our <a href="/terms-and-conditions">Terms & Conditions</a> and <a href="/privacy-policy">Privacy Policy</a>.
		</p>
	</div>
</div>
