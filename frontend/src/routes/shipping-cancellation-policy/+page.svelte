<script lang="ts">
	import { siteConfig } from '$lib/site.config';
	const year = new Date().getFullYear();
</script>

<div class="container-narrow">
	<h1>Shipping & Cancellation Policy</h1>
	<div class="card">
		<p><strong>Effective Date:</strong> December 23, {year}</p>
		<h2>1. Digital Delivery (No Physical Shipping)</h2>
		<p>{siteConfig.name} deals exclusively in digital products, online courses, and downloadable software. <strong>No physical shipping is required or provided.</strong> Access instructions or confirmation emails are delivered digitally following successful payment verification.</p>
		<h2>2. Order Cancellation</h2>
		<p>Because digital access and registration are processed immediately upon payment confirmation, orders cannot be cancelled once completed. Please review our <a href="/refund-policy">Refund Policy</a> or <a href="/contact">contact us</a> if you need assistance.</p>
		<p class="muted" style="font-size:13px;margin-top:20px;">© {year} {siteConfig.name}. All Rights Reserved.</p>
	</div>
</div>
