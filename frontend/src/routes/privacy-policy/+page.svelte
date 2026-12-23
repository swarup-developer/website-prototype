<script lang="ts">
	import { siteConfig } from '$lib/site.config';
	const year = new Date().getFullYear();
</script>

<div class="container-narrow">
	<h1>Privacy Policy</h1>
	<div class="card">
		<p><strong>Effective Date:</strong> December 23, {year}</p>
		<p>{siteConfig.name} ("we," "us," or "our") operates <strong>{siteConfig.domain}</strong>. This Privacy Policy explains how we collect, use, store, and protect your personal information when you visit our website, create an account, submit a contact form, or register for a course.</p>

		<h2>1. Information We Collect</h2>
		<ul>
			<li><strong>Account Information:</strong> Display name, email address, and securely hashed password (PBKDF2-HMAC-SHA512 with a unique random salt). If you choose Sign In with Google, we receive your name and email address from Google.</li>
			<li><strong>Contact Form Submissions:</strong> Your name, email address, subject, and message content so we can respond to your inquiry.</li>
			<li><strong>Course Registrations & Payments:</strong> Name, email address, phone number, payment transaction ID, and amount paid. We <strong>never</strong> store card numbers, UPI PINs, or bank credentials — all payments are processed securely by Razorpay.</li>
			<li><strong>Essential Cookies:</strong> We use HTTP-only, signed session cookies strictly for authentication and CSRF protection. We do not sell your personal data or run invasive ad trackers.</li>
		</ul>

		<h2>2. How We Use Your Information</h2>
		<ul>
			<li>To provide, maintain, and secure your account and website features.</li>
			<li>To respond to messages, support requests, and course inquiries.</li>
			<li>To confirm course registrations and send transactional emails (such as password reset links).</li>
			<li>To prevent fraud, abuse, and unauthorized access.</li>
		</ul>

		<h2>3. Third-Party Services</h2>
		<p>We may rely on trusted infrastructure providers to operate the site, including <strong>Razorpay</strong> (payment processing), <strong>Google OAuth</strong> (optional sign-in), <strong>Cloudflare</strong> (DNS/security), and SMTP email providers for transactional notifications.</p>

		<h2>4. Data Security & Retention</h2>
		<p>All traffic is encrypted over HTTPS (TLS). Passwords are stored exclusively as salted cryptographic hashes, and admin/session cookies are signed with HMAC-SHA256. We retain account and transaction records only as long as necessary to provide services or comply with legal obligations.</p>

		<h2>5. Your Rights</h2>
		<p>You may request access, correction, or deletion of your personal data at any time by contacting us through our <a href="/contact">Contact page</a>.</p>

		<h2>6. Updates & Contact</h2>
		<p>We may update this policy periodically; the effective date above reflects the latest revision. Questions? Please <a href="/contact">contact us</a>.</p>
		<p class="muted" style="font-size:13px;margin-top:20px;">© {year} {siteConfig.name}. All Rights Reserved.</p>
	</div>
</div>
