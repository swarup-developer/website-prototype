<script lang="ts">
	import { goto } from '$app/navigation';
	import { api } from '$lib/api';
	import { toastError, toastSuccess } from '$lib/toast.svelte';

	let email = $state('');
	let password = $state('');
	let rememberMe = $state(false);
	let loading = $state(false);

	let adminLoginInit = false;
	$effect(() => {
		if (adminLoginInit) return;
		adminLoginInit = true;
		(async () => {
			try {
				const s = await api('/api/auth/session');
				if (s.loggedIn) goto('/admin/dashboard', { invalidateAll: true });
			} catch {
				// stay on login page
			}
		})();
	});

	async function handleLogin(e: SubmitEvent) {
		e.preventDefault();
		loading = true;
		try {
			await api('/api/auth/login', {
				method: 'POST',
				body: JSON.stringify({ email, password, rememberMe })
			});
			toastSuccess('Login successful!');
			goto('/admin/dashboard', { invalidateAll: true });
		} catch (err: any) {
			toastError(err.message || 'Invalid email or password.');
		} finally {
			loading = false;
		}
	}
</script>

<div class="container-narrow" style="max-width: 440px; padding-top: 64px;">
	<div class="card">
		<h1 style="margin-top: 0; text-align: center;">Admin Login</h1>
		<form onsubmit={handleLogin}>
			<div class="field">
				<label for="login-email">Email</label>
				<input id="login-email" class="input" type="email" autocomplete="email" bind:value={email} required />
			</div>
			<div class="field">
				<label for="login-password">Password</label>
				<input id="login-password" class="input" type="password" autocomplete="current-password" bind:value={password} required />
			</div>
			<div class="field" style="display:flex;align-items:center;gap:8px;">
				<input id="remember-me" type="checkbox" bind:checked={rememberMe} />
				<label for="remember-me" style="margin:0;font-weight:500;">Keep me logged in (7 days)</label>
			</div>
			<button class="btn btn-primary" style="width:100%;" type="submit" disabled={loading}>
				{loading ? 'Signing in...' : 'Login'}
			</button>
		</form>
		<div style="text-align:center;margin-top:16px;font-size:14px;">
			<a href="/admin/forgot-password">Forgot password?</a> · <a href="/">Back to Website</a>
		</div>
	</div>
</div>
