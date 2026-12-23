<script lang="ts">
	import { siteConfig } from '$lib/site.config';
	const year = new Date().getFullYear();
</script>

<div class="container-narrow">
	<h1>Terms and Conditions</h1>
	<div class="card">
		<p><strong>Effective Date:</strong> December 23, {year}</p>
		<p>Welcome to <strong>{siteConfig.domain}</strong>. By accessing or using this website, creating an account, downloading resources, or purchasing any digital course or product, you agree to be bound by these Terms and Conditions.</p>

		<h2>1. Use of the Website</h2>
		<p>You agree to use this website lawfully and respectfully. You must not attempt to gain unauthorized access to any system, disrupt service availability, scrape private endpoints, submit spam or malicious payloads, or impersonate others.</p>

		<h2>2. Accounts & Security</h2>
		<ul>
			<li>You are responsible for maintaining the confidentiality of your login credentials.</li>
			<li>You must provide accurate information when registering an account or purchasing a course.</li>
			<li>We reserve the right to suspend or remove accounts that violate these terms or compromise security.</li>
		</ul>

		<h2>3. Intellectual Property</h2>
		<p>All original articles, tutorials, source code, software, course materials, branding, and visual assets published on <strong>{siteConfig.domain}</strong> are the intellectual property of {siteConfig.name} unless otherwise noted (for example, open-source licenses). You may not redistribute, resell, or republish paid course materials without written permission.</p>

		<h2>4. Digital Products, Courses & Payments</h2>
		<p>All payments are processed securely via Razorpay in Indian Rupees (INR). Because digital products and courses grant immediate access to proprietary content, <strong>all sales are final and non-refundable</strong>. Please review our <a href="/refund-policy">Refund Policy</a> and <a href="/shipping-cancellation-policy">Shipping & Cancellation Policy</a> before purchasing.</p>

		<h2>5. Disclaimer & Limitation of Liability</h2>
		<p>Content and software on this website are provided "as is" without warranties of any kind. To the fullest extent permitted by law, {siteConfig.name} shall not be liable for any indirect, incidental, or consequential damages arising from your use of the website, articles, or downloads.</p>

		<h2>6. Governing Law & Contact</h2>
		<p>These Terms are governed by the laws of {siteConfig.jurisdiction}. If you have questions about these Terms, please <a href="/contact">contact us</a>.</p>
		<p class="muted" style="font-size:13px;margin-top:20px;">© {year} {siteConfig.name}. All Rights Reserved.</p>
	</div>
</div>
