<script lang="ts">
	import { siteConfig } from '$lib/site.config';
	const year = new Date().getFullYear();
</script>

<div class="container-narrow">
	<h1>Refund Policy</h1>
	<div class="card">
		<p><strong>Effective Date:</strong> December 23, {year}</p>
		<p>Because <strong>{siteConfig.domain}</strong> provides digital products, downloadable software, and online courses with immediate digital delivery, we maintain a strict <strong>No Refund Policy</strong>.</p>
		<h2>Key Terms</h2>
		<ul>
			<li><strong>All Sales Are Final:</strong> Purchases of online courses, digital downloads, and software licenses are non-refundable and non-exchangeable once payment is confirmed.</li>
			<li><strong>Duplicate or Failed Charges:</strong> If you experience a verified duplicate payment or were charged without receiving confirmation due to a technical error on our platform, please <a href="/contact">contact us</a> within 7 days with your Razorpay Payment ID so we can investigate and resolve it.</li>
		</ul>
		<p>Please review all course descriptions and details carefully before completing a purchase.</p>
		<p class="muted" style="font-size:13px;margin-top:20px;">© {year} {siteConfig.name}. All Rights Reserved.</p>
	</div>
</div>
