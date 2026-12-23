<script lang="ts">
	import { tick } from 'svelte';
	import { goto, replaceState } from '$app/navigation';
	import { page } from '$app/stores';
	import { api } from '$lib/api';
	import { siteConfig } from '$lib/site.config';
	import { toastError, toastSuccess } from '$lib/toast.svelte';

	let email = $state('');
	let password = $state('');
	let rememberMe = $state(true);
	let loading = $state(false);
	let googleConfigured = $state(false);
	let supabaseConfigured = $state(false);
	let oauthError = $derived($page.url.searchParams.get('error') || '');

	function goHome() {
		return goto('/', { invalidateAll: true, replaceState: true });
	}

	let loginInit = false;
	$effect(() => {
		if (loginInit) return;
		loginInit = true;
		(async () => {
			// Handle Supabase OAuth callback (#access_token=...)
			if (window.location.hash && window.location.hash.includes('access_token=')) {
				const params = new URLSearchParams(window.location.hash.slice(1));
				const accessToken = params.get('access_token');
				if (accessToken) {
					// Let SvelteKit finish mounting its root before updating router state.
					await tick();
					// Remove the OAuth fragment from browser history even if the exchange fails.
					replaceState('/login', $page.state);
					loading = true;
					try {
						const res = await api('/api/auth/supabase/session', {
							method: 'POST',
							body: JSON.stringify({ accessToken })
						});
						toastSuccess(res.message || 'Signed in with Google!');
						await goHome();
						return;
					} catch (err: any) {
						toastError(err.message || 'Could not complete Google sign-in.');
					} finally {
						loading = false;
					}
				}
			}

			if ($page.data.sessionUser && !oauthError) {
				await goHome();
				return;
			}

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
			if (oauthError) {
				toastError(`Sign-in error: ${oauthError.replaceAll('_', ' ')}`);
			}
		})();
	});

	async function handleSignIn(e: SubmitEvent) {
		e.preventDefault();
		loading = true;
		try {
			await api('/api/auth/login', {
				method: 'POST',
				body: JSON.stringify({ email, password, rememberMe })
			});
			toastSuccess('Signed in successfully!');
			await goHome();
		} catch (err: any) {
			toastError(err.message || 'Invalid email or password.');
		} finally {
			loading = false;
		}
	}
</script>

<div class="container-narrow" style="max-width: 440px; padding-top: 48px;">
	<div class="card">
		<h1 style="margin-top:0;text-align:center;">Sign In</h1>
		<p class="muted" style="text-align:center;font-size:14px;">{siteConfig.pages.loginSubtitle} ({siteConfig.domain})</p>

		{#if supabaseConfigured}
			<a data-sveltekit-reload href="/api/auth/supabase/google" class="btn btn-secondary" style="width:100%;margin-bottom:16px;">
				Continue with Google
			</a>
			<div style="text-align:center;margin-bottom:16px;" class="muted">— or sign in with email —</div>
		{:else if googleConfigured}
			<a data-sveltekit-reload href="/api/auth/google" class="btn btn-secondary" style="width:100%;margin-bottom:16px;">
				Continue with Google
			</a>
			<div style="text-align:center;margin-bottom:16px;" class="muted">— or sign in with email —</div>
		{/if}

		<form onsubmit={handleSignIn}>
			<div class="field">
				<label for="si-email">Email</label>
				<input id="si-email" class="input" type="email" autocomplete="email" bind:value={email} required />
			</div>
			<div class="field">
				<label for="si-pw">Password</label>
				<input id="si-pw" class="input" type="password" autocomplete="current-password" bind:value={password} required />
			</div>
			<div class="field" style="display:flex;align-items:center;gap:8px;">
				<input id="si-rem" type="checkbox" bind:checked={rememberMe} />
				<label for="si-rem" style="margin:0;font-weight:500;">Keep me signed in</label>
			</div>
			<button class="btn btn-primary" style="width:100%;" type="submit" disabled={loading}>
				{loading ? 'Signing in...' : 'Sign In'}
			</button>
		</form>

		<div style="text-align:center;margin-top:16px;font-size:14px;">
			<a href="/admin/forgot-password">Forgot password?</a> · Don't have an account? <a href="/signup">Create one</a>
		</div>
	</div>
</div>
