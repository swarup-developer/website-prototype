<script lang="ts">
	import { page } from '$app/stores';
	import { api } from '$lib/api';
	import { toastError, toastSuccess } from '$lib/toast.svelte';

	let course = $state<any>(null);
	let loading = $state(true);
	let formData = $state<Record<string, string>>({ fullName: '', email: '', phone: '' });
	let submitting = $state(false);
	let paidDone = $state(false);

	let courseInit = false;
	$effect(() => {
		if (courseInit) return;
		const slug = $page.params.slug;
		if (!slug) return;
		courseInit = true;
		(async () => {
			try {
				course = await api(`/api/courses/${slug}`);
			} catch {
				course = null;
			} finally {
				loading = false;
			}

			// Handle Razorpay callback return
			const sp = $page.url.searchParams;
			const paymentId = sp.get('razorpay_payment_id');
			const linkId = sp.get('razorpay_payment_link_id');
			const tempId = sp.get('tempId');
			if (paymentId && linkId && tempId && course) {
				try {
					const saved = await api(`/api/courses/temp-store?id=${encodeURIComponent(tempId)}`);
					await api('/api/courses/submit', {
						method: 'POST',
						body: JSON.stringify({
							payment_link_id: linkId,
							payment_id: paymentId,
							courseTitle: course.title,
							formData: saved.formData,
							finalPrice: saved.finalPrice
						})
					});
					paidDone = true;
					toastSuccess('Registration complete! Payment verified.');
				} catch (err: any) {
					toastError(err.message || 'Payment verification failed.');
				}
			}
		})();
	});

	async function handleRegister(e: SubmitEvent) {
		e.preventDefault();
		if (!course) return;
		submitting = true;
		try {
			const finalPrice = course.discountedPrice && course.discountedPrice < course.price ? course.discountedPrice : course.price;
			const { tempId } = await api('/api/courses/temp-store', {
				method: 'POST',
				body: JSON.stringify({ formData, finalPrice })
			});
			const callbackUrl = `${window.location.origin}/courses/${course.slug}?tempId=${encodeURIComponent(tempId)}`;
			const res = await api('/api/courses/create-payment-link', {
				method: 'POST',
				body: JSON.stringify({
					amount: finalPrice,
					courseTitle: course.title,
					customerDetails: {
						name: formData.fullName,
						email: formData.email,
						phone: formData.phone
					},
					callbackUrl
				})
			});
			window.location.href = res.short_url;
		} catch (err: any) {
			toastError(err.message || 'Could not start payment.');
		} finally {
			submitting = false;
		}
	}
</script>

<div class="container-narrow">
	<p><a href="/courses">← Back to Courses</a></p>
	{#if loading}
		<p class="muted">Loading course...</p>
	{:else if !course}
		<div class="card"><h1>Course not found</h1></div>
	{:else}
		<div class="card">
			<h1 style="margin-top: 0;">{course.title}</h1>
			<p class="muted">{course.description}</p>
			<div class="prose">{@html course.detailedDescription}</div>
		</div>

		<div class="card">
			<h2>Register</h2>
			{#if paidDone}
				<p><strong>Thank you!</strong> Your payment was verified and registration is confirmed.</p>
			{:else}
				<form onsubmit={handleRegister}>
					<div class="field">
						<label for="reg-name">Full Name</label>
						<input id="reg-name" class="input" type="text" bind:value={formData.fullName} required />
					</div>
					<div class="field">
						<label for="reg-email">Email</label>
						<input id="reg-email" class="input" type="email" bind:value={formData.email} required />
					</div>
					<div class="field">
						<label for="reg-phone">Phone Number</label>
						<input id="reg-phone" class="input" type="tel" bind:value={formData.phone} required />
					</div>
					<button class="btn btn-primary" type="submit" disabled={submitting}>
						{submitting ? 'Redirecting to payment...' : course.registrationButtonText || 'Register & Pay'}
					</button>
				</form>
			{/if}
		</div>
	{/if}
</div>
