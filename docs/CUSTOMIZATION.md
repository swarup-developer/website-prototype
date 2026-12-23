# Customization Checklist

Use this checklist to turn the **Portfolio Website Prototype** into your own personal website.

---

## 1. Quick Find & Replace

Search across the project for these placeholder strings and replace them with your own details:

| Placeholder | Replace With | Example |
| --- | --- | --- |
| `Your Name` | Your full name or brand | `Alex Rivera` |
| `example.com` | Your domain (without `https://`) | `alexrivera.dev` |
| `https://example.com` | Your full site URL | `https://alexrivera.dev` |
| `contact@example.com` | Your public email address | `hello@alexrivera.dev` |
| `mail.example.com` | Your SMTP mail server host | `smtp.gmail.com` |
| `your-username` | Your GitHub / LinkedIn / X handles | `alexrivera` |

---

## 2. File-by-File Customization

### Identity, Navigation & Footer
- [`frontend/src/app.html`](../frontend/src/app.html) — Browser tab `<title>` and SEO `<meta name="description">`.
- [`frontend/src/routes/+layout.svelte`](../frontend/src/routes/+layout.svelte) — Site header brand name, tagline, navigation links, social media links, and footer copyright line.
- [`frontend/src/app.css`](../frontend/src/app.css) — Brand colors, typography, card styles, buttons, and spacing.

### Pages Content
- [`frontend/src/routes/+page.svelte`](../frontend/src/routes/+page.svelte) — Hero heading, subtitle, welcome message, "What I Do" cards, and call-to-action.
- [`frontend/src/routes/about/+page.svelte`](../frontend/src/routes/about/+page.svelte) — Your biography, education/background, highlights, technical skills, and hobbies.
- [`frontend/src/routes/login/+page.svelte`](../frontend/src/routes/login/+page.svelte) & [`frontend/src/routes/signup/+page.svelte`](../frontend/src/routes/signup/+page.svelte) — Welcome text on sign-in and sign-up cards.
- [`frontend/src/routes/setup/+page.svelte`](../frontend/src/routes/setup/+page.svelte) — Default placeholders shown during the one-time setup wizard.

### Legal & Policy Pages
Update these pages to match your location, business rules, and contact details:
- [`frontend/src/routes/privacy-policy/+page.svelte`](../frontend/src/routes/privacy-policy/+page.svelte)
- [`frontend/src/routes/terms-and-conditions/+page.svelte`](../frontend/src/routes/terms-and-conditions/+page.svelte)
- [`frontend/src/routes/refund-policy/+page.svelte`](../frontend/src/routes/refund-policy/+page.svelte)
- [`frontend/src/routes/shipping-cancellation-policy/+page.svelte`](../frontend/src/routes/shipping-cancellation-policy/+page.svelte)
- [`frontend/src/routes/accessibility-statement/+page.svelte`](../frontend/src/routes/accessibility-statement/+page.svelte)

### Dynamic Backend Content
- [`src/db.rs`](../src/db.rs) — Default `displayName`, `replyEmail`, and starter `blogCategories` inserted into a brand-new SQLite database.
- [`src/handlers/daily.rs`](../src/handlers/daily.rs) — Edit the **Tip of the Day** list and upcoming **festival/holiday greetings** shown on the homepage.
- [`src/handlers/blogs.rs`](../src/handlers/blogs.rs) — RSS feed title and description (`/api/rss.xml`).
- [`src/handlers/newsletter.rs`](../src/handlers/newsletter.rs) — Newsletter welcome, unsubscribe, and broadcast email wording.
- [`src/handlers/auth.rs`](../src/handlers/auth.rs) — Password reset email wording.
- [`src/handlers/contact.rs`](../src/handlers/contact.rs) & [`src/integrations.rs`](../src/integrations.rs) — Default email sender display name fallback.

### Deployment Files
- [`deploy/site.env.example`](../deploy/site.env.example) — Copy to `data/site.env` and set your real `SITE_URL`, `SESSION_SECRET`, and optional integration keys.
- [`deploy/website-prototype.service`](../deploy/website-prototype.service) — Replace `YOUR_LINUX_USER`, `/opt/website-prototype`, and `https://example.com`.
- [`.github/workflows/deploy.yml`](../.github/workflows/deploy.yml) — Configure GitHub Secrets (`DEPLOY_SSH_KEY`, `DEPLOY_HOST`, `DEPLOY_USER`) if you want auto-deployment.

---

## 3. Making the Site Open to Visitors Without Logging In

Out of the box, visitors are redirected to `/login` unless they're viewing one of the routes listed in `PUBLIC_PATHS` inside [`frontend/src/routes/+layout.svelte`](../frontend/src/routes/+layout.svelte).

To make your portfolio readable by everyone right away:
1. Open `frontend/src/routes/+layout.svelte`.
2. Update `PUBLIC_PATHS` to include the pages you want open to the public:
   ```ts
   const PUBLIC_PATHS = [
       '/',
       '/about',
       '/projects',
       '/blogs',
       '/courses',
       '/contact',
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
   ```
3. Rebuild the frontend:
   ```bash
   cd frontend && bun run build
   ```

---

## 4. Customizing Through the Admin Console (No Code Changes)

After creating your admin account, you can manage the following live from `/admin/dashboard`:
- Site Display Name & Public Reply Email
- Blog Categories (comma-separated)
- Blog Posts, Projects, and Courses
- Uploaded images & files
- Newsletter subscribers & campaigns
- Contact form replies
- SMTP and Supabase Auth settings
