<script lang="ts">
	import { goto } from '$app/navigation';
	import { api, formatDate } from '$lib/api';
	import { toastError, toastSuccess } from '$lib/toast.svelte';

	let profile = $state<any>(null);
	let loading = $state(true);
	let displayName = $state('');
	let currentPassword = $state('');
	let newPassword = $state('');
	let confirmPassword = $state('');

	let profileInit = false;
	$effect(() => {
		if (profileInit) return;
		profileInit = true;
		(async () => {
			try {
				profile = await api('/api/auth/profile');
				displayName = profile.displayName || '';
			} catch {
				goto('/login', { invalidateAll: true });
			} finally {
				loading = false;
			}
		})();
	});

	async function saveProfile(e: SubmitEvent) {
		e.preventDefault();
		try {
			const res = await api('/api/auth/profile', {
				method: 'PUT',
				body: JSON.stringify({ displayName })
			});
			profile.displayName = res.displayName;
			toastSuccess(res.message);
		} catch (err: any) {
			toastError(err.message || 'Could not update profile.');
		}
	}

	async function changePw(e: SubmitEvent) {
		e.preventDefault();
		if (newPassword !== confirmPassword) {
			toastError('New passwords do not match.');
			return;
		}
		try {
			const res = await api('/api/auth/change-password', {
				method: 'POST',
				body: JSON.stringify({ currentPassword, newPassword })
			});
			toastSuccess(res.message);
			currentPassword = '';
			newPassword = '';
			confirmPassword = '';
		} catch (err: any) {
			toastError(err.message || 'Could not change password.');
		}
	}

	async function signOut() {
		await api('/api/auth/logout', { method: 'POST' });
		toastSuccess('Signed out.');
		goto('/login', { invalidateAll: true });
	}
</script>

<div class="container-narrow">
	{#if loading}
		<p class="muted">Loading profile...</p>
	{:else if profile}
		<div style="display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap;gap:12px;">
			<h1>My Profile</h1>
			<button class="btn btn-danger btn-sm" onclick={signOut}>Sign Out</button>
		</div>

		<div class="card">
			<h2 style="margin-top:0;">Account Details</h2>
			<p><strong>Name:</strong> {profile.displayName}</p>
			<p><strong>Email:</strong> {profile.email}</p>
			<p>
				<strong>Role:</strong>
				{#if profile.role === 'admin'}
					<span class="badge badge-approved">Owner / Administrator</span>
				{:else}
					<span class="badge badge-draft">{profile.role}</span>
				{/if}
			</p>
			<p><strong>Member since:</strong> {formatDate(profile.createdAt)}</p>
			{#if profile.role === 'admin'}
				<div style="margin-top:16px;">
					<a href="/admin/dashboard" class="btn btn-primary btn-sm">Open Admin Console →</a>
				</div>
			{/if}
		</div>

		<div class="card">
			<h2 style="margin-top:0;">Update Display Name</h2>
			<form onsubmit={saveProfile}>
				<div class="field">
					<label for="pf-name">Display Name</label>
					<input id="pf-name" class="input" bind:value={displayName} required />
				</div>
				<button class="btn btn-primary" type="submit">Save Profile</button>
			</form>
		</div>

		<div class="card">
			<h2 style="margin-top:0;">Change Password</h2>
			<form onsubmit={changePw}>
				<div class="field">
					<label for="cp-cur">Current Password</label>
					<input id="cp-cur" class="input" type="password" bind:value={currentPassword} required />
				</div>
				<div class="field">
					<label for="cp-new">New Password (min 8 characters)</label>
					<input id="cp-new" class="input" type="password" minlength="8" bind:value={newPassword} required />
				</div>
				<div class="field">
					<label for="cp-conf">Confirm New Password</label>
					<input id="cp-conf" class="input" type="password" minlength="8" bind:value={confirmPassword} required />
				</div>
				<button class="btn btn-secondary" type="submit">Change Password</button>
			</form>
		</div>
	{/if}
</div>
