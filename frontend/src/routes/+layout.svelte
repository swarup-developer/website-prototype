<script lang="ts">
	import '../app.css';
	import { clock } from '$lib/clock';
	import { goto } from '$app/navigation';
	import { page } from '$app/stores';
	import { api } from '$lib/api';
	import { toasts, toastSuccess } from '$lib/toast.svelte';

	let { children, data } = $props();
	let menuOpen = $state(false);
	let sessionUser = $derived(data.sessionUser);
	let menuButton = $state<HTMLButtonElement>();
	let year = $derived($clock.getFullYear());

	function handleEscape(event: KeyboardEvent) {
		if (event.key === 'Escape' && menuOpen) {
			closeMenu();
			menuButton?.focus();
		}
	}

	const PUBLIC_PATHS = [
		'/login',
		'/signup',
		'/setup',
		'/admin',
		'/privacy-policy',
		'/terms-and-conditions',
		'/refund-policy',
		'/shipping-cancellation-policy',
		'/accessibility-statement'
	];

	let isAdmin = $derived($page.url.pathname.startsWith('/admin') || $page.url.pathname.startsWith('/setup'));
	let isPublicPath = $derived(
		PUBLIC_PATHS.some((p) => $page.url.pathname === p || $page.url.pathname.startsWith(p + '/'))
	);

	const navLinks = [
		{ href: '/', label: 'Home' },
		{ href: '/about', label: 'About' },
		{ href: '/projects', label: 'Projects' },
		{ href: '/blogs', label: 'Blogs' },
		{ href: '/courses', label: 'Courses' },
		{ href: '/contact', label: 'Contact' }
	];

	$effect(() => {
		if (!sessionUser && !isPublicPath) goto('/login', { replaceState: true });
	});

	function closeMenu() {
		menuOpen = false;
	}

	async function signOut() {
		await api('/api/auth/logout', { method: 'POST' });
		menuOpen = false;
		toastSuccess('Signed out.');
		goto('/login', { invalidateAll: true });
	}
</script>

<svelte:window onkeydown={handleEscape} />

<a href="#main-content" class="skip-link">Skip to Main Content</a>

{#if !isAdmin}
	<header class="site-header">
		<div class="header-inner">
			<a href="/" class="brand" onclick={closeMenu}>
				<span class="brand-name">Your Name</span>
				<span class="brand-tag">Software Developer</span>
			</a>

			<div class="header-actions">
				{#if sessionUser}
					{#if sessionUser.role === 'admin'}
						<a href="/admin/dashboard" class="btn btn-primary btn-sm desktop-only">Admin Console</a>
					{/if}
					<a href="/profile" class="btn btn-secondary btn-sm desktop-only">Profile</a>
					<button type="button" class="btn btn-danger btn-sm desktop-only" onclick={signOut}>Sign Out</button>
				{:else}
					<a href="/login" class="btn btn-secondary btn-sm desktop-only">Sign In</a>
					<a href="/signup" class="btn btn-primary btn-sm desktop-only">Create Account</a>
				{/if}
				<button
					type="button"
					class="btn btn-secondary btn-sm menu-btn"
					bind:this={menuButton}
					aria-expanded={menuOpen}
					aria-controls="main-nav"
					aria-label={menuOpen ? "Close navigation menu" : "Menu, open navigation"}
					onclick={() => (menuOpen = !menuOpen)}
				>
					{menuOpen ? 'Close' : 'Menu'}
				</button>
			</div>

			<nav id="main-nav" class:open={menuOpen} aria-label="Main Navigation">
				{#each navLinks as link}
					<a
						href={link.href}
						class:active={link.href === '/' ? $page.url.pathname === '/' : $page.url.pathname.startsWith(link.href)}
						aria-current={(link.href === '/' ? $page.url.pathname === '/' : $page.url.pathname.startsWith(link.href)) ? 'page' : undefined}
						onclick={closeMenu}
					>
						{link.label}
					</a>
				{/each}
				<div class="mobile-auth">
					{#if sessionUser}
						{#if sessionUser.role === 'admin'}
							<a href="/admin/dashboard" class="signup-link" onclick={closeMenu}>Admin Console</a>
						{/if}
						<a href="/profile" onclick={closeMenu}>Profile ({sessionUser.username})</a>
						<button type="button" class="btn btn-danger btn-sm" onclick={signOut}>Sign Out</button>
					{:else}
						<a href="/login" onclick={closeMenu}>Sign In</a>
						<a href="/signup" class="signup-link" onclick={closeMenu}>Create Account</a>
					{/if}
				</div>
			</nav>
		</div>
	</header>
{/if}

<main id="main-content" tabindex="-1">
	{#if isPublicPath || sessionUser}
		{@render children()}
	{:else}
		<div class="container-narrow" style="padding-top:48px;text-align:center;">
			<div class="card">
				<h1>Sign In Required</h1>
				<p class="muted">Please sign in or create an account to access this website.</p>
				<div style="display:flex;gap:10px;justify-content:center;flex-wrap:wrap;">
					<a href="/login" class="btn btn-primary">Sign In</a>
					<a href="/signup" class="btn btn-secondary">Create Account</a>
				</div>
			</div>
		</div>
	{/if}
</main>

{#if !isAdmin}
	<footer class="site-footer">
		<div class="container">
			<div class="social-row">
				<a href="https://github.com/your-username" target="_blank" rel="noopener noreferrer">GitHub</a>
				<a href="https://www.linkedin.com/in/your-username/" target="_blank" rel="noopener noreferrer">LinkedIn</a>
				<a href="https://x.com/your-username" target="_blank" rel="noopener noreferrer">Twitter</a>
			</div>
			<div class="policy-row">
				<a href="/privacy-policy">Privacy Policy</a>
				<a href="/terms-and-conditions">Terms & Conditions</a>
				<a href="/refund-policy">Refund Policy</a>
				<a href="/shipping-cancellation-policy">Shipping & Cancellation</a>
				<a href="/accessibility-statement">Accessibility Statement</a>
			</div>
			<p class="copy">© {year} Your Name. All Rights Reserved. Designed & maintained by <a href="https://example.com">Your Name</a>.</p>
		</div>
	</footer>
{/if}

<div class="toast-container" aria-live="polite" aria-atomic="true">
	{#each toasts as t (t.id)}
		<div class="toast toast-{t.kind}" role="status">{t.message}</div>
	{/each}
</div>

<style>
	.site-header {
		background: #fff;
		box-shadow: 0 3px 16px #1024440d;
		border-top: 4px solid #087673;
		max-height: 85dvh;
		overflow-y: auto;
		border-bottom: 1px solid var(--border);
		position: sticky;
		top: 0;
		z-index: 100;
	}
	.header-inner {
		max-width: 1200px;
		margin: 0 auto;
		padding: 12px 20px;
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 16px;
		flex-wrap: wrap;
	}
	.brand {
		display: flex;
		flex-direction: column;
		text-decoration: none;
		color: var(--text);
	}
	.brand-name {
		font-weight: 800;
		font-size: 20px;
		color: #12345a;
		line-height: 1.2;
	}
	.brand-tag {
		font-size: 12px;
		color: var(--muted);
	}
	.header-actions {
		display: flex;
		align-items: center;
		gap: 8px;
		order: 3;
	}
	.menu-btn {
		display: none;
	}
	.mobile-auth {
		display: none;
	}
	nav {
		display: flex;
		gap: 6px;
		align-items: center;
		order: 2;
	}
	nav a {
		text-decoration: none;
		color: var(--muted);
		font-weight: 600;
		padding: 8px 12px;
		border-radius: 8px;
	}
	nav a:hover {
		background: #f1f5f9;
		color: var(--primary);
	}
	nav a.active {
		background: var(--primary-dark);
		color: #fff;
	}
	@media (max-width: 1120px) {
		.desktop-only {
			display: none;
		}
		.menu-btn {
			display: inline-flex;
		}
		nav {
			display: none;
			width: 100%;
			flex-direction: column;
			align-items: stretch;
			order: 4;
			padding-top: 8px;
			border-top: 1px solid var(--border);
		}
		nav.open {
			display: flex;
		}
		.mobile-auth {
			display: flex;
			flex-direction: column;
			gap: 8px;
			margin-top: 8px;
			padding-top: 10px;
			border-top: 1px solid var(--border);
		}
		.mobile-auth a.signup-link {
			background: var(--primary-dark);
			color: #fff;
			text-align: center;
		}
	}
	.site-footer {
		background: #0f172a;
		color: #cbd5e1;
		padding: 32px 0;
		margin-top: 48px;
		text-align: center;
	}
	.site-footer a {
		color: #93c5fd;
		text-decoration: none;
	}
	.site-footer a:hover {
		text-decoration: underline;
	}
	.social-row, .policy-row {
		display: flex;
		gap: 18px;
		justify-content: center;
		flex-wrap: wrap;
		margin-bottom: 12px;
	}
	.copy {
		font-size: 13px;
		color: #94a3b8;
		margin: 12px 0 0;
	}
</style>
