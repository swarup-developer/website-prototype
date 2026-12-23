<script lang="ts">
	import { goto } from '$app/navigation';
	import { api, formatDate } from '$lib/api';
	import { toastError, toastSuccess } from '$lib/toast.svelte';

	type Tab = 'overview' | 'blogs' | 'newsletter' | 'projects' | 'courses' | 'messages' | 'users' | 'registrations' | 'uploads' | 'settings';
	let tab = $state<Tab>('overview');
	let user = $state<any>(null);
	let loading = $state(true);

	let blogs = $state<any[]>([]);
	let projects = $state<any[]>([]);
	let courses = $state<any[]>([]);
	let messages = $state<any[]>([]);
	let users = $state<any[]>([]);
	let registrations = $state<any[]>([]);
	let uploads = $state<any[]>([]);
	let categoriesList = $state<string[]>(['Accessibility', 'Web Development', 'AI & Automation', 'Audio Games', 'Tutorials', 'News']);
	let trendingTags = $state<string[]>([]);
	let selectedTagPick = $state('');
	let customTagInput = $state('');
	let subscribers = $state<any[]>([]);
	let subscriberStats = $state({ total: 0, active: 0 });
	let nlBlogId = $state('');
	let nlSubject = $state('');
	let nlHtml = $state('');
	let nlSending = $state(false);
	let settings = $state<any>({
		displayName: 'Your Name',
		replyEmail: 'contact@example.com',
		smtpHost: '',
		smtpPort: 465,
		smtpSecure: true,
		blogCategories: []
	});
	let categoriesText = $state('');

	// Blog filters & preview
	let blogSearch = $state('');
	let blogStatusFilter = $state('all');
	let showBlogPreview = $state(false);
	let blogTextarea = $state<HTMLTextAreaElement | null>(null);

	let filteredBlogs = $derived(
		blogs.filter((b) => {
			const matchStatus = blogStatusFilter === 'all' || b.status === blogStatusFilter;
			const q = blogSearch.trim().toLowerCase();
			const matchQ = !q || b.title.toLowerCase().includes(q) || (b.authorName || '').toLowerCase().includes(q);
			return matchStatus && matchQ;
		})
	);

	// Editors
	let blogForm = $state({ id: '', title: '', content: '', categories: 'Web Development', tags: '', saveAsDraft: false });

	let currentTags = $derived(
		blogForm.tags
			.split(',')
			.map((t) => t.trim().toLowerCase())
			.filter(Boolean)
	);

	// Smart matching: ranks trending tags that match the current blog title/content/category
	let suggestedTags = $derived.by(() => {
		const haystack = `${blogForm.title} ${blogForm.categories} ${blogForm.content}`.toLowerCase();
		const matching: string[] = [];
		const rest: string[] = [];
		for (const tag of trendingTags) {
			if (currentTags.includes(tag)) continue;
			const parts = tag.split('-').filter((p) => p.length > 2);
			const isMatch = haystack.includes(tag) || parts.some((p) => haystack.includes(p));
			if (isMatch) matching.push(tag);
			else rest.push(tag);
		}
		return [...matching, ...rest].slice(0, 8);
	});

	function addTag(tag: string) {
		const clean = tag.trim().toLowerCase().replace(/\s+/g, '-');
		if (!clean || currentTags.includes(clean)) return;
		blogForm.tags = [...currentTags, clean].join(', ');
	}

	function removeTag(tag: string) {
		blogForm.tags = currentTags.filter((t) => t !== tag).join(', ');
	}
	let projectForm = $state({ id: '', name: '', description: '', projectLink: '' });
	let courseForm = $state({ id: '', title: '', description: '', detailedDescription: '', price: '0', discountedPrice: '', isRefundable: false });
	let newUser = $state({ email: '', displayName: '', password: '', userRole: 'author' });
	let resetPwMap = $state<Record<string, string>>({});
	let selectedConv = $state<any>(null);
	let replyText = $state('');

	function insertTag(open: string, close: string, placeholder = 'text') {
		if (!blogTextarea) {
			blogForm.content += `${open}${placeholder}${close}`;
			return;
		}
		const start = blogTextarea.selectionStart;
		const end = blogTextarea.selectionEnd;
		const selected = blogForm.content.slice(start, end) || placeholder;
		blogForm.content = blogForm.content.slice(0, start) + open + selected + close + blogForm.content.slice(end);
		setTimeout(() => blogTextarea?.focus(), 0);
	}

	async function loadAll() {
		try {
			blogs = await api('/api/blogs');
			projects = await api('/api/projects');
			courses = await api('/api/courses');
			try {
				const [cats, tags] = await Promise.all([
					api('/api/blogs/categories'),
					api('/api/blogs/trending-tags')
				]);
				if (Array.isArray(cats) && cats.length > 0) categoriesList = cats;
				if (Array.isArray(tags)) trendingTags = tags;
			} catch {
				// keep defaults
			}
			if (user?.role === 'admin') {
				messages = await api('/api/contact');
				users = await api('/api/admin/users');
				registrations = await api('/api/admin/registrations');
				uploads = await api('/api/admin/uploads');
				const nlRes = await api('/api/admin/newsletter/subscribers');
				subscribers = nlRes.subscribers || [];
				subscriberStats = { total: nlRes.total || 0, active: nlRes.active || 0 };
				settings = await api('/api/settings');
				categoriesText = Array.isArray(settings.blogCategories) ? settings.blogCategories.join(', ') : '';
			}
		} catch (err: any) {
			toastError(err.message);
		}
	}

	let dashInit = false;
	$effect(() => {
		if (dashInit) return;
		dashInit = true;
		(async () => {
			try {
				const s = await api('/api/auth/session');
				if (!s.loggedIn) {
					goto('/admin', { invalidateAll: true });
					return;
				}
				user = s.user;
				await loadAll();
			} catch {
				goto('/admin', { invalidateAll: true });
			} finally {
				loading = false;
			}
		})();
	});

	async function logout() {
		await api('/api/auth/logout', { method: 'POST' });
		goto('/admin', { invalidateAll: true });
	}

	// BLOGS
	async function saveBlog(e: SubmitEvent) {
		e.preventDefault();
		try {
			if (blogForm.id) {
				await api(`/api/blogs/${blogForm.id}`, {
					method: 'PUT',
					body: JSON.stringify({
						title: blogForm.title,
						content: blogForm.content,
						categories: blogForm.categories,
						tags: blogForm.tags,
						saveAsDraft: blogForm.saveAsDraft
					})
				});
				toastSuccess('Blog updated!');
			} else {
				await api('/api/blogs', {
					method: 'POST',
					body: JSON.stringify({
						title: blogForm.title,
						content: blogForm.content,
						categories: blogForm.categories,
						tags: blogForm.tags,
						saveAsDraft: blogForm.saveAsDraft
					})
				});
				toastSuccess(blogForm.saveAsDraft ? 'Draft saved!' : 'Blog published!');
			}
			blogForm = { id: '', title: '', content: '', categories: 'Web Development', tags: '', saveAsDraft: false };
			showBlogPreview = false;
			blogs = await api('/api/blogs');
		} catch (err: any) {
			toastError(err.message);
		}
	}
	function editBlog(b: any) {
		blogForm = {
			id: b.id,
			title: b.title,
			content: b.content,
			categories: b.categories?.[0] || '',
			tags: Array.isArray(b.tags) ? b.tags.join(', ') : '',
			saveAsDraft: b.status === 'draft'
		};
		tab = 'blogs';
		window.scrollTo({ top: 0, behavior: 'smooth' });
	}
	async function deleteBlog(id: string) {
		if (!confirm('Delete this blog post?')) return;
		await api(`/api/blogs/${id}`, { method: 'DELETE' });
		blogs = await api('/api/blogs');
		toastSuccess('Blog deleted.');
	}
	async function setBlogStatus(id: string, status: string) {
		await api(`/api/blogs/${id}/status`, { method: 'POST', body: JSON.stringify({ status }) });
		blogs = await api('/api/blogs');
		toastSuccess(`Blog marked ${status}.`);
	}
	async function fixSlugs() {
		try {
			const res = await api('/api/admin/blogs/fix-slugs', { method: 'POST' });
			toastSuccess(res.message);
			blogs = await api('/api/blogs');
		} catch (err: any) {
			toastError(err.message);
		}
	}

	// PROJECTS
	async function saveProject(e: SubmitEvent) {
		e.preventDefault();
		try {
			if (projectForm.id) {
				await api(`/api/projects/${projectForm.id}`, { method: 'PUT', body: JSON.stringify(projectForm) });
				toastSuccess('Project updated!');
			} else {
				await api('/api/projects', { method: 'POST', body: JSON.stringify(projectForm) });
				toastSuccess('Project created!');
			}
			projectForm = { id: '', name: '', description: '', projectLink: '' };
			projects = await api('/api/projects');
		} catch (err: any) {
			toastError(err.message);
		}
	}
	async function deleteProject(id: string) {
		if (!confirm('Delete this project?')) return;
		await api(`/api/projects/${id}`, { method: 'DELETE' });
		projects = await api('/api/projects');
		toastSuccess('Project deleted.');
	}

	// COURSES
	async function saveCourse(e: SubmitEvent) {
		e.preventDefault();
		try {
			const payload = {
				title: courseForm.title,
				description: courseForm.description,
				detailedDescription: courseForm.detailedDescription,
				price: Number(courseForm.price),
				discountedPrice: courseForm.discountedPrice ? Number(courseForm.discountedPrice) : null,
				isRefundable: courseForm.isRefundable
			};
			if (courseForm.id) {
				await api(`/api/courses/${courseForm.id}`, { method: 'PUT', body: JSON.stringify(payload) });
				toastSuccess('Course updated!');
			} else {
				await api('/api/courses', { method: 'POST', body: JSON.stringify(payload) });
				toastSuccess('Course created!');
			}
			courseForm = { id: '', title: '', description: '', detailedDescription: '', price: '0', discountedPrice: '', isRefundable: false };
			courses = await api('/api/courses');
		} catch (err: any) {
			toastError(err.message);
		}
	}
	async function deleteCourse(id: string) {
		if (!confirm('Delete this course?')) return;
		await api(`/api/courses/${id}`, { method: 'DELETE' });
		courses = await api('/api/courses');
		toastSuccess('Course deleted.');
	}

	// MESSAGES
	async function openConv(id: string) {
		selectedConv = await api(`/api/contact/${id}`);
	}
	async function deleteConv(id: string) {
		if (!confirm('Delete this conversation?')) return;
		await api(`/api/contact/${id}`, { method: 'DELETE' });
		if (selectedConv?.id === id) selectedConv = null;
		messages = await api('/api/contact');
		toastSuccess('Conversation deleted.');
	}
	async function sendReply(e: SubmitEvent) {
		e.preventDefault();
		if (!selectedConv) return;
		try {
			const res = await api('/api/messages/reply', {
				method: 'POST',
				body: JSON.stringify({ conversationId: selectedConv.id, text: replyText })
			});
			toastSuccess(res.message);
			replyText = '';
			selectedConv = await api(`/api/contact/${selectedConv.id}`);
			messages = await api('/api/contact');
		} catch (err: any) {
			toastError(err.message);
		}
	}

	// USERS
	async function createUser(e: SubmitEvent) {
		e.preventDefault();
		try {
			await api('/api/admin/users', { method: 'POST', body: JSON.stringify(newUser) });
			toastSuccess('User created!');
			newUser = { email: '', displayName: '', password: '', userRole: 'author' };
			users = await api('/api/admin/users');
		} catch (err: any) {
			toastError(err.message);
		}
	}
	async function resetUserPw(id: string) {
		const pw = resetPwMap[id] || '';
		if (pw.length < 8) {
			toastError('Password must be at least 8 characters.');
			return;
		}
		try {
			await api(`/api/admin/users/${id}/reset-password`, { method: 'POST', body: JSON.stringify({ newPassword: pw }) });
			toastSuccess('Password reset!');
			resetPwMap[id] = '';
		} catch (err: any) {
			toastError(err.message);
		}
	}

	// UPLOADS
	async function handleUpload(e: Event) {
		const input = e.currentTarget as HTMLInputElement;
		const file = input.files?.[0];
		if (!file) return;
		const fd = new FormData();
		fd.append('file', file);
		try {
			const res = await api('/api/admin/uploads', { method: 'POST', body: fd });
			toastSuccess(`Uploaded: ${res.url}`);
			uploads = await api('/api/admin/uploads');
		} catch (err: any) {
			toastError(err.message);
		} finally {
			input.value = '';
		}
	}

	async function deleteSubscriber(id: string) {
		if (!confirm('Remove this subscriber?')) return;
		await api(`/api/admin/newsletter/subscribers/${id}`, { method: 'DELETE' });
		const nlRes = await api('/api/admin/newsletter/subscribers');
		subscribers = nlRes.subscribers || [];
		subscriberStats = { total: nlRes.total || 0, active: nlRes.active || 0 };
		toastSuccess('Subscriber removed.');
	}
	async function sendNewsletter(e: SubmitEvent) {
		e.preventDefault();
		if (!confirm(`Send this email to ${subscriberStats.active} active subscriber(s)?`)) return;
		nlSending = true;
		try {
			const res = await api('/api/admin/newsletter/send', {
				method: 'POST',
				body: JSON.stringify({
					blogId: nlBlogId || null,
					subject: nlSubject,
					html: nlHtml
				})
			});
			toastSuccess(res.message);
			nlBlogId = '';
			nlSubject = '';
			nlHtml = '';
		} catch (err: any) {
			toastError(err.message || 'Failed to send newsletter.');
		} finally {
			nlSending = false;
		}
	}

	// SETTINGS & BACKUP
	async function saveSettings(e: SubmitEvent) {
		e.preventDefault();
		try {
			await api('/api/settings', {
				method: 'POST',
				body: JSON.stringify({
					...settings,
					blogCategories: categoriesText.split(',').map((s) => s.trim()).filter(Boolean)
				})
			});
			settings = await api('/api/settings');
			categoriesText = Array.isArray(settings.blogCategories) ? settings.blogCategories.join(', ') : '';
			toastSuccess('All settings saved!');
		} catch (err: any) {
			toastError(err.message);
		}
	}
	async function testSupabase() {
		try {
			const res = await api('/api/admin/settings/test-supabase', { method: 'POST' });
			toastSuccess(res.message);
		} catch (err: any) {
			toastError(err.message || 'Supabase connection test failed.');
		}
	}
	async function restoreBackup(e: Event) {
		const input = e.currentTarget as HTMLInputElement;
		const file = input.files?.[0];
		if (!file) return;
		const fd = new FormData();
		fd.append('backupFile', file);
		try {
			const res = await api('/api/admin/backup/restore', { method: 'POST', body: fd });
			toastSuccess(res.message);
			await loadAll();
		} catch (err: any) {
			toastError(err.message);
		} finally {
			input.value = '';
		}
	}
</script>

{#if loading}
	<div class="container"><p class="muted">Loading admin console...</p></div>
{:else if user}
	<header class="admin-bar">
		<div class="container" style="display:flex;justify-content:space-between;align-items:center;padding-top:12px;padding-bottom:12px;flex-wrap:wrap;gap:10px;">
			<div><strong>Admin Console</strong> · {user.username} ({user.role})</div>
			<div style="display:flex;gap:8px;flex-wrap:wrap;">
				<a href="/blogs" class="btn btn-secondary btn-sm">Public Blogs</a>
				<a href="/api/rss.xml" target="_blank" class="btn btn-secondary btn-sm">RSS</a>
				<a href="/api/sitemap.xml" target="_blank" class="btn btn-secondary btn-sm">Sitemap</a>
				<a href="/" class="btn btn-secondary btn-sm">View Site</a>
				<button class="btn btn-danger btn-sm" onclick={logout}>Logout</button>
			</div>
		</div>
	</header>

	<div class="container">
		<nav class="tabs" aria-label="Admin Sections">
			{#each (user.role === 'admin' ? ['overview', 'blogs', 'newsletter', 'projects', 'courses', 'messages', 'users', 'registrations', 'uploads', 'settings'] : ['overview', 'blogs']) as t}
				<button class="btn btn-sm {tab === t ? 'btn-primary' : 'btn-secondary'}" onclick={() => (tab = t as Tab)}>
					{t.charAt(0).toUpperCase() + t.slice(1)}
				</button>
			{/each}
		</nav>

		{#if tab === 'overview'}
			<div class="card" style="display:flex;gap:10px;flex-wrap:wrap;align-items:center;">
				<strong>Quick Actions:</strong>
				<button class="btn btn-primary btn-sm" onclick={() => (tab = 'blogs')}>+ Write Blog</button>
				{#if user.role === 'admin'}
					<button class="btn btn-secondary btn-sm" onclick={() => (tab = 'projects')}>+ Add Project</button>
					<button class="btn btn-secondary btn-sm" onclick={() => (tab = 'courses')}>+ Add Course</button>
					<button class="btn btn-secondary btn-sm" onclick={() => (tab = 'messages')}>View Messages ({messages.filter((m) => !m.isRead).length} unread)</button>
					<a href="/api/admin/backup/export" class="btn btn-secondary btn-sm">Download Backup ZIP</a>
				{/if}
			</div>

			<div class="grid-3">
				<div class="card"><h3>Blogs</h3><p style="font-size:28px;font-weight:800;margin:0;">{blogs.length}</p><p class="muted" style="margin:4px 0 0;font-size:13px;">{blogs.filter((b) => b.status === 'approved').length} published · {blogs.filter((b) => b.status === 'draft').length} draft</p></div>
				<div class="card"><h3>Projects</h3><p style="font-size:28px;font-weight:800;margin:0;">{projects.length}</p></div>
				<div class="card"><h3>Courses</h3><p style="font-size:28px;font-weight:800;margin:0;">{courses.length}</p></div>
				{#if user.role === 'admin'}
					<div class="card"><h3>Messages</h3><p style="font-size:28px;font-weight:800;margin:0;">{messages.length}</p><p class="muted" style="margin:4px 0 0;font-size:13px;">{messages.filter((m) => !m.isRead).length} unread</p></div>
					<div class="card"><h3>Users</h3><p style="font-size:28px;font-weight:800;margin:0;">{users.length}</p></div>
					<div class="card"><h3>Registrations</h3><p style="font-size:28px;font-weight:800;margin:0;">{registrations.length}</p></div>
					<div class="card"><h3>Subscribers</h3><p style="font-size:28px;font-weight:800;margin:0;">{subscriberStats.active}</p><p class="muted" style="margin:4px 0 0;font-size:13px;">{subscriberStats.total} total</p></div>
				{/if}
			</div>

		{:else if tab === 'newsletter'}
			<div class="card">
				<h2>Send Blog Update / Newsletter ({subscriberStats.active} active)</h2>
				<form onsubmit={sendNewsletter}>
					<div class="field">
						<label for="nl-blog">Pick a Blog Post (optional — auto-builds email with link)</label>
						<select id="nl-blog" class="select" bind:value={nlBlogId}>
							<option value="">— Custom Newsletter Message —</option>
							{#each blogs.filter((b) => b.status === 'approved') as b}
								<option value={b.id}>{b.title}</option>
							{/each}
						</select>
					</div>
					{#if !nlBlogId}
						<div class="field"><label for="nl-sub">Subject</label><input id="nl-sub" class="input" bind:value={nlSubject} required /></div>
						<div class="field"><label for="nl-body">HTML Message</label><textarea id="nl-body" class="textarea" bind:value={nlHtml} required></textarea></div>
					{/if}
					<button class="btn btn-primary" type="submit" disabled={nlSending || subscriberStats.active === 0}>
						{nlSending ? 'Sending...' : `Send to ${subscriberStats.active} Subscriber(s)`}
					</button>
				</form>
			</div>
			<div class="card table-wrap">
				<h2>Subscribers ({subscriberStats.total})</h2>
				<table>
					<thead><tr><th>Email</th><th>Name</th><th>Status</th><th>Date</th><th>Action</th></tr></thead>
					<tbody>
						{#each subscribers as s (s.id)}
							<tr>
								<td>{s.email}</td>
								<td>{s.name || '—'}</td>
								<td><span class="badge {s.isActive ? 'badge-approved' : 'badge-draft'}">{s.isActive ? 'Active' : 'Unsubscribed'}</span></td>
								<td>{formatDate(s.subscribedAt)}</td>
								<td><button class="btn btn-danger btn-sm" onclick={() => deleteSubscriber(s.id)}>Remove</button></td>
							</tr>
						{/each}
					</tbody>
				</table>
			</div>

		{:else if tab === 'blogs'}
			<div class="card">
				<div style="display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap;gap:8px;margin-bottom:12px;">
					<h2 style="margin:0;">{blogForm.id ? 'Edit Blog Post' : 'Write New Blog Post'}</h2>
					<button type="button" class="btn btn-secondary btn-sm" onclick={() => (showBlogPreview = !showBlogPreview)}>
						{showBlogPreview ? 'Back to Editor' : 'Preview Post'}
					</button>
				</div>
				{#if showBlogPreview}
					<div class="prose" style="padding:16px;border:1px solid var(--border);border-radius:8px;background:#f8fafc;">
						<h1>{blogForm.title || 'Untitled Post'}</h1>
						{@html blogForm.content}
					</div>
				{:else}
					<form onsubmit={saveBlog}>
						<div class="field"><label for="b-title">Title</label><input id="b-title" class="input" bind:value={blogForm.title} required /></div>
						<div class="grid-2">
							<div class="field">
								<label for="b-cat">Category</label>
								<select id="b-cat" class="select" bind:value={blogForm.categories}>
									{#each categoriesList as cat}
										<option value={cat}>{cat}</option>
									{/each}
									{#if blogForm.categories && !categoriesList.includes(blogForm.categories)}
										<option value={blogForm.categories}>{blogForm.categories}</option>
									{/if}
								</select>
							</div>
							<div class="field">
								<label for="b-tag-pick">Trending Tags (choose from list)</label>
								<div style="display:flex;gap:6px;">
									<select id="b-tag-pick" class="select" bind:value={selectedTagPick} onchange={() => { if (selectedTagPick) { addTag(selectedTagPick); selectedTagPick = ''; } }}>
										<option value="">+ Select a trending tag...</option>
										{#each trendingTags as tag}
											<option value={tag}>#{tag}</option>
										{/each}
									</select>
								</div>
							</div>
						</div>
						<div class="field">
							<label for="b-tag-custom">Add Custom Tag</label>
							<div style="display:flex;gap:6px;margin-bottom:8px;">
								<input id="b-tag-custom" class="input" type="text" placeholder="Type a tag and click Add" bind:value={customTagInput} onkeydown={(e) => { if (e.key === 'Enter') { e.preventDefault(); addTag(customTagInput); customTagInput = ''; } }} />
								<button type="button" class="btn btn-secondary btn-sm" onclick={() => { addTag(customTagInput); customTagInput = ''; }}>Add</button>
							</div>
							{#if currentTags.length > 0}
								<div style="display:flex;gap:6px;flex-wrap:wrap;margin-bottom:8px;">
									{#each currentTags as tag}
										<button type="button" class="badge badge-approved" style="border:0;cursor:pointer;" onclick={() => removeTag(tag)} aria-label={`Remove tag ${tag}`}>
											#{tag} ×
										</button>
									{/each}
								</div>
							{/if}
							{#if suggestedTags.length > 0}
								<div style="display:flex;gap:6px;flex-wrap:wrap;align-items:center;">
									<span class="muted" style="font-size:12px;">Matching trending:</span>
									{#each suggestedTags as sTag}
										<button type="button" class="badge badge-draft" style="border:0;cursor:pointer;" onclick={() => addTag(sTag)}>
											+ #{sTag}
										</button>
									{/each}
								</div>
							{/if}
						</div>
						<div class="field">
							<label for="b-content">Content (HTML supported, sanitized on save)</label>
							<div role="toolbar" aria-label="Formatting toolbar" style="display:flex;gap:6px;flex-wrap:wrap;margin-bottom:6px;">
								<button type="button" class="btn btn-secondary btn-sm" onclick={() => insertTag('<h2>', '</h2>', 'Heading')}>H2</button>
								<button type="button" class="btn btn-secondary btn-sm" onclick={() => insertTag('<strong>', '</strong>', 'bold')}>Bold</button>
								<button type="button" class="btn btn-secondary btn-sm" onclick={() => insertTag('<em>', '</em>', 'italic')}>Italic</button>
								<button type="button" class="btn btn-secondary btn-sm" onclick={() => insertTag('<p>', '</p>', 'Paragraph text')}>P</button>
								<button type="button" class="btn btn-secondary btn-sm" onclick={() => insertTag('<ul>\n  <li>', '</li>\n</ul>', 'List item')}>List</button>
								<button type="button" class="btn btn-secondary btn-sm" onclick={() => insertTag('<pre><code>', '</code></pre>', 'code')}>Code</button>
								<button type="button" class="btn btn-secondary btn-sm" onclick={() => insertTag('<blockquote>', '</blockquote>', 'Quote')}>Quote</button>
								<button type="button" class="btn btn-secondary btn-sm" onclick={() => insertTag('<a href="https://">', '</a>', 'link text')}>Link</button>
							</div>
							<textarea id="b-content" class="textarea" style="min-height:220px;" bind:this={blogTextarea} bind:value={blogForm.content} required></textarea>
						</div>
						<div class="field" style="display:flex;align-items:center;gap:8px;">
							<input id="b-draft" type="checkbox" bind:checked={blogForm.saveAsDraft} />
							<label for="b-draft" style="margin:0;">Save as draft</label>
						</div>
						<button class="btn btn-primary" type="submit">{blogForm.id ? 'Update Post' : blogForm.saveAsDraft ? 'Save Draft' : 'Publish Post'}</button>
						{#if blogForm.id}
							<button type="button" class="btn btn-secondary" onclick={() => (blogForm = { id: '', title: '', content: '', categories: 'Web Development', tags: '', saveAsDraft: false })}>Cancel</button>
						{/if}
					</form>
				{/if}
			</div>

			<div class="card table-wrap">
				<div style="display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap;gap:10px;margin-bottom:12px;">
					<h2 style="margin:0;">All Blog Posts ({filteredBlogs.length})</h2>
					<div style="display:flex;gap:8px;flex-wrap:wrap;">
						<input class="input" type="search" placeholder="Search posts..." bind:value={blogSearch} style="max-width:200px;padding:6px 10px;" />
						<select class="select" bind:value={blogStatusFilter} style="max-width:140px;padding:6px 10px;">
							<option value="all">All Status</option>
							<option value="approved">Approved</option>
							<option value="pending">Pending</option>
							<option value="draft">Draft</option>
							<option value="rejected">Rejected</option>
						</select>
						{#if user.role === 'admin'}
							<button class="btn btn-secondary btn-sm" onclick={fixSlugs}>Fix Slugs</button>
						{/if}
					</div>
				</div>
				<table>
					<thead><tr><th>Title</th><th>Status</th><th>Likes</th><th>Updated</th><th>Actions</th></tr></thead>
					<tbody>
						{#each filteredBlogs as b (b.id)}
							<tr>
								<td><a href={`/blogs/${b.slug}`} target="_blank">{b.title}</a></td>
								<td><span class="badge badge-{b.status}">{b.status}</span></td>
								<td>{b.likes ?? 0}</td>
								<td>{formatDate(b.lastUpdatedAt)}</td>
								<td style="display:flex;gap:6px;flex-wrap:wrap;">
									<button class="btn btn-secondary btn-sm" onclick={() => editBlog(b)}>Edit</button>
									{#if user.role === 'admin' && b.status !== 'approved'}
										<button class="btn btn-primary btn-sm" onclick={() => setBlogStatus(b.id, 'approved')}>Approve</button>
									{/if}
									<button class="btn btn-danger btn-sm" onclick={() => deleteBlog(b.id)}>Delete</button>
								</td>
							</tr>
						{/each}
					</tbody>
				</table>
			</div>

		{:else if tab === 'projects'}
			<div class="card">
				<h2>{projectForm.id ? 'Edit Project' : 'Add Project'}</h2>
				<form onsubmit={saveProject}>
					<div class="field"><label for="p-name">Project Name</label><input id="p-name" class="input" bind:value={projectForm.name} required /></div>
					<div class="field"><label for="p-link">Download / Repo URL</label><input id="p-link" class="input" type="url" bind:value={projectForm.projectLink} /></div>
					<div class="field"><label for="p-desc">Description (HTML)</label><textarea id="p-desc" class="textarea" bind:value={projectForm.description} required></textarea></div>
					<button class="btn btn-primary" type="submit">{projectForm.id ? 'Update Project' : 'Add Project'}</button>
				</form>
			</div>
			<div class="card table-wrap">
				<table>
					<thead><tr><th>Name</th><th>Slug</th><th>Actions</th></tr></thead>
					<tbody>
						{#each projects as p (p.id)}
							<tr>
								<td>{p.name}</td>
								<td>{p.slug}</td>
								<td style="display:flex;gap:6px;">
									<button class="btn btn-secondary btn-sm" onclick={() => (projectForm = { id: p.id, name: p.name, description: p.description, projectLink: p.projectLink || '' })}>Edit</button>
									<button class="btn btn-danger btn-sm" onclick={() => deleteProject(p.id)}>Delete</button>
								</td>
							</tr>
						{/each}
					</tbody>
				</table>
			</div>

		{:else if tab === 'courses'}
			<div class="card">
				<h2>{courseForm.id ? 'Edit Course' : 'Add Course'}</h2>
				<form onsubmit={saveCourse}>
					<div class="field"><label for="c-title">Title</label><input id="c-title" class="input" bind:value={courseForm.title} required /></div>
					<div class="field"><label for="c-desc">Short Description</label><input id="c-desc" class="input" bind:value={courseForm.description} required /></div>
					<div class="grid-2">
						<div class="field"><label for="c-price">Price (INR)</label><input id="c-price" class="input" type="number" bind:value={courseForm.price} required /></div>
						<div class="field"><label for="c-disc">Discounted Price (optional)</label><input id="c-disc" class="input" type="number" bind:value={courseForm.discountedPrice} /></div>
					</div>
					<div class="field"><label for="c-det">Detailed Description (HTML)</label><textarea id="c-det" class="textarea" bind:value={courseForm.detailedDescription}></textarea></div>
					<button class="btn btn-primary" type="submit">{courseForm.id ? 'Update Course' : 'Add Course'}</button>
				</form>
			</div>
			<div class="card table-wrap">
				<table>
					<thead><tr><th>Title</th><th>Price</th><th>Actions</th></tr></thead>
					<tbody>
						{#each courses as c (c.id)}
							<tr>
								<td>{c.title}</td>
								<td>₹{c.price}</td>
								<td style="display:flex;gap:6px;">
									<button class="btn btn-secondary btn-sm" onclick={() => (courseForm = { id: c.id, title: c.title, description: c.description, detailedDescription: c.detailedDescription, price: String(c.price), discountedPrice: c.discountedPrice ? String(c.discountedPrice) : '', isRefundable: !!c.isRefundable })}>Edit</button>
									<button class="btn btn-danger btn-sm" onclick={() => deleteCourse(c.id)}>Delete</button>
								</td>
							</tr>
						{/each}
					</tbody>
				</table>
			</div>

		{:else if tab === 'messages'}
			<div class="grid-2">
				<div class="card">
					<h2>Inbox</h2>
					{#each messages as m (m.id)}
						<div style="padding:10px;border-bottom:1px solid var(--border);display:flex;justify-content:space-between;align-items:center;gap:8px;">
							<div>
								<strong>{m.userName}</strong> {#if !m.isRead}<span class="badge badge-pending">New</span>{/if}<br />
								<span class="muted" style="font-size:12px;">{m.userEmail} · {formatDate(m.lastUpdatedAt)}</span>
							</div>
							<div style="display:flex;gap:6px;">
								<button class="btn btn-secondary btn-sm" onclick={() => openConv(m.id)}>Open</button>
								<button class="btn btn-danger btn-sm" onclick={() => deleteConv(m.id)}>Delete</button>
							</div>
						</div>
					{/each}
				</div>
				<div class="card">
					{#if selectedConv}
						<h3>{selectedConv.userName} ({selectedConv.userEmail})</h3>
						{#each selectedConv.messages as msg}
							<div style="margin-bottom:10px;padding:10px;border-radius:8px;background:{msg.sender === 'admin' ? '#dbeafe' : '#f1f5f9'};">
								<strong>{msg.sender}:</strong> {msg.text}
							</div>
						{/each}
						<form onsubmit={sendReply}>
							<div class="field"><textarea class="textarea" placeholder="Write your reply..." bind:value={replyText} required></textarea></div>
							<button class="btn btn-primary btn-sm" type="submit">Send Reply</button>
						</form>
					{:else}
						<p class="muted">Select a conversation to view and reply.</p>
					{/if}
				</div>
			</div>

		{:else if tab === 'users'}
			<div class="card">
				<h2>Create User</h2>
				<form onsubmit={createUser} class="grid-2">
					<div class="field"><label for="u-email">Email</label><input id="u-email" class="input" type="email" bind:value={newUser.email} required /></div>
					<div class="field"><label for="u-name">Display Name</label><input id="u-name" class="input" bind:value={newUser.displayName} required /></div>
					<div class="field"><label for="u-pw">Password (min 8)</label><input id="u-pw" class="input" type="password" minlength="8" bind:value={newUser.password} required /></div>
					<div class="field">
						<label for="u-role">Role</label>
						<select id="u-role" class="select" bind:value={newUser.userRole}>
							<option value="author">Author</option>
							<option value="admin">Admin</option>
						</select>
					</div>
					<div><button class="btn btn-primary" type="submit">Create User</button></div>
				</form>
			</div>
			<div class="card table-wrap">
				<table>
					<thead><tr><th>Name</th><th>Email</th><th>Role</th><th>Reset Password</th></tr></thead>
					<tbody>
						{#each users as u (u.id)}
							<tr>
								<td>{u.displayName}</td>
								<td>{u.email}</td>
								<td>{u.role}</td>
								<td style="display:flex;gap:6px;">
									<input class="input" type="password" placeholder="New password" bind:value={resetPwMap[u.id]} style="max-width:180px;" />
									<button class="btn btn-secondary btn-sm" onclick={() => resetUserPw(u.id)}>Reset</button>
								</td>
							</tr>
						{/each}
					</tbody>
				</table>
			</div>

		{:else if tab === 'registrations'}
			<div class="card table-wrap">
				<h2>Course Registrations</h2>
				<table>
					<thead><tr><th>Course</th><th>Amount</th><th>Payment ID</th><th>Date</th></tr></thead>
					<tbody>
						{#each registrations as r (r.id)}
							<tr>
								<td>{r.courseTitle}</td>
								<td>₹{r.amountPaid}</td>
								<td>{r.paymentId}</td>
								<td>{formatDate(r.createdAt)}</td>
							</tr>
						{/each}
					</tbody>
				</table>
			</div>

		{:else if tab === 'uploads'}
			<div class="card">
				<h2>Upload File (Server Local Storage)</h2>
				<p class="muted" style="font-size:13px;margin-top:0;">Files are saved directly on your server disk under <code>data/uploads/</code> and served at <code>/uploads/</code>.</p>
				<input type="file" onchange={handleUpload} />
			</div>
			<div class="card table-wrap">
				<table>
					<thead><tr><th>Filename</th><th>Storage</th><th>URL</th></tr></thead>
					<tbody>
						{#each uploads as u (u.id)}
							<tr>
								<td>{u.filename}</td>
								<td>{u.storage}</td>
								<td><a href={u.url} target="_blank">{u.url}</a></td>
							</tr>
						{/each}
					</tbody>
				</table>
			</div>

		{:else if tab === 'settings'}
			<form onsubmit={saveSettings}>
				<div class="card">
					<h2>Site & Blog Settings</h2>
					<div class="grid-2">
						<div class="field"><label for="s-name">Display Name</label><input id="s-name" class="input" bind:value={settings.displayName} /></div>
						<div class="field"><label for="s-reply">Reply Email</label><input id="s-reply" class="input" bind:value={settings.replyEmail} /></div>
					</div>
					<div class="field"><label for="s-cats">Blog Categories (comma separated)</label><input id="s-cats" class="input" bind:value={categoriesText} /></div>
				</div>

				<div class="card">
					<div style="display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap;gap:8px;margin-bottom:10px;">
						<h2 style="margin:0;">Supabase (Google Sign-In & Auth)</h2>
						<span class="badge {settings.supabaseConfigured ? 'badge-approved' : 'badge-pending'}">
							{settings.supabaseConfigured ? 'Configured' : 'Not Configured'}
						</span>
					</div>
					<p class="muted" style="font-size:13px;margin-top:0;">
						Enable Google provider in your Supabase Dashboard → Authentication → Providers, and add <code>https://example.com/login</code> as an allowed Redirect URL. Leave secret fields as <code>********</code> to keep saved values.
					</p>
					<div class="grid-2">
						<div class="field"><label for="sb-url">Supabase Project URL</label><input id="sb-url" class="input" type="url" placeholder="https://xyz.supabase.co" bind:value={settings.supabaseUrl} /></div>
						<div class="field"><label for="sb-pub">Publishable / Anon Key</label><input id="sb-pub" class="input" type="text" placeholder="sb_publishable_..." bind:value={settings.supabasePublishableKey} /></div>
					</div>
					<div class="field"><label for="sb-sec">Secret Key (optional, server-side only — never sent to browser)</label><input id="sb-sec" class="input" type="password" placeholder="Leave blank to keep existing" bind:value={settings.supabaseSecretKey} /></div>
					<button type="button" class="btn btn-secondary btn-sm" onclick={testSupabase}>Test Supabase Connection</button>
				</div>

				<div class="card">
					<div style="display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap;gap:8px;margin-bottom:10px;">
						<h2 style="margin:0;">SMTP Email (Newsletter, Replies & Reset Links)</h2>
						<span class="badge {settings.smtpConfigured ? 'badge-approved' : 'badge-pending'}">
							{settings.smtpConfigured ? 'Configured' : 'Not Configured'}
						</span>
					</div>
					<div class="grid-2">
						<div class="field"><label for="s-host">SMTP Host</label><input id="s-host" class="input" placeholder="mail.example.com" bind:value={settings.smtpHost} /></div>
						<div class="field"><label for="s-port">SMTP Port</label><input id="s-port" class="input" type="number" bind:value={settings.smtpPort} /></div>
						<div class="field"><label for="s-user">SMTP Username</label><input id="s-user" class="input" placeholder="contact@example.com" bind:value={settings.smtpUser} /></div>
						<div class="field"><label for="s-pass">SMTP Password</label><input id="s-pass" class="input" type="password" bind:value={settings.smtpPass} /></div>
					</div>
					<div class="field" style="display:flex;align-items:center;gap:8px;">
						<input id="s-sec" type="checkbox" bind:checked={settings.smtpSecure} />
						<label for="s-sec" style="margin:0;">Use TLS / SSL (recommended for port 465)</label>
					</div>
				</div>

				<div class="card">
					<div style="display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap;gap:8px;margin-bottom:10px;">
						<h2 style="margin:0;">Razorpay Payments (Courses)</h2>
						<span class="badge {settings.razorpayConfigured ? 'badge-approved' : 'badge-pending'}">
							{settings.razorpayConfigured ? 'Configured' : 'Not Configured'}
						</span>
					</div>
					<div class="grid-2">
						<div class="field"><label for="rz-id">Razorpay Key ID</label><input id="rz-id" class="input" bind:value={settings.razorpayKeyId} /></div>
						<div class="field"><label for="rz-sec">Razorpay Key Secret</label><input id="rz-sec" class="input" type="password" bind:value={settings.razorpayKeySecret} /></div>
					</div>
				</div>

				<div class="card">
					<div style="display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap;gap:8px;margin-bottom:10px;">
						<h2 style="margin:0;">Direct Google OAuth (Optional Alternative)</h2>
						<span class="badge {settings.googleConfigured ? 'badge-approved' : 'badge-draft'}">
							{settings.googleConfigured ? 'Configured' : 'Not Configured'}
						</span>
					</div>
					<div class="grid-2">
						<div class="field"><label for="go-id">Google Client ID</label><input id="go-id" class="input" type="password" bind:value={settings.googleClientId} /></div>
						<div class="field"><label for="go-sec">Google Client Secret</label><input id="go-sec" class="input" type="password" bind:value={settings.googleClientSecret} /></div>
					</div>
				</div>

				<div style="margin-bottom:20px;">
					<button class="btn btn-primary" type="submit">Save All Settings</button>
				</div>
			</form>

			<div class="card">
				<h2>Backup & Restore</h2>
				<div style="display:flex;gap:12px;flex-wrap:wrap;align-items:center;">
					<a href="/api/admin/backup/export" class="btn btn-secondary">Download Backup ZIP</a>
					<label class="btn btn-secondary" style="cursor:pointer;">
						Restore Backup ZIP
						<input type="file" accept=".zip" onchange={restoreBackup} style="display:none;" />
					</label>
				</div>
			</div>
		{/if}
	</div>
{/if}

<style>
	.admin-bar {
		background: #fff;
		border-bottom: 1px solid var(--border);
	}
	.tabs {
		display: flex;
		gap: 8px;
		flex-wrap: wrap;
		margin-bottom: 20px;
	}
</style>
