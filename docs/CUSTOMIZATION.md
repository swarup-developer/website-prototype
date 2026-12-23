# Customization Checklist

Most of the website's visible text lives in **one single file** so you don't have to hunt through every page.

---

## 1. The Fastest Way (Edit 1 File)

Open **[`frontend/src/lib/site.config.ts`](../frontend/src/lib/site.config.ts)** and update:
- **Identity:** `name`, `role`, `tagline`, `domain`, `url`, `email`, `jurisdiction`
- **Social Links:** `socials` array (add/remove links freely)
- **Home Page:** hero description, welcome message, "What I Do" cards, and call-to-action
- **About Page:** intro, background, highlights, technical skills, and interests
- **Page Subtitles:** blogs, projects, courses, contact, login, and signup wording

Changing `site.config.ts` automatically updates the **Header**, **Footer**, **Home**, **About**, **Blogs**, **Projects**, **Courses**, **Contact**, **Login**, **Signup**, **Setup**, and all **5 Policy Pages**!

Then rebuild the frontend:
```bash
cd frontend && bun run build
```

> **Want an AI assistant to do everything for you?** Copy the ready-made prompt from **[`docs/AI_SETUP_PROMPT.md`](AI_SETUP_PROMPT.md)**.

---

## 2. Optional Extra Files to Update

### Browser Title & SEO Meta Description
- [`frontend/src/app.html`](../frontend/src/app.html) — `<title>` and `<meta name="description">`.
- [`frontend/src/app.css`](../frontend/src/app.css) — Brand colors, typography, card styles, buttons, and spacing.

### Backend Defaults (Database, Emails, RSS & Feeds)
- [`src/db.rs`](../src/db.rs) — Default `displayName`, `replyEmail`, and starter `blogCategories` inserted into a brand-new SQLite database.
- [`src/handlers/daily.rs`](../src/handlers/daily.rs) — Customize the **Tip of the Day** list and upcoming **festival/holiday greetings**.
- [`src/handlers/blogs.rs`](../src/handlers/blogs.rs) — RSS feed title and description (`/api/rss.xml`).
- [`src/handlers/newsletter.rs`](../src/handlers/newsletter.rs) — Newsletter welcome, unsubscribe, and broadcast email wording.
- [`src/handlers/auth.rs`](../src/handlers/auth.rs) — Password reset email wording.
- [`src/handlers/contact.rs`](../src/handlers/contact.rs) & [`src/integrations.rs`](../src/integrations.rs) — Default email sender display name fallback.
- [`src/config.rs`](../src/config.rs) — Default fallback `SITE_URL` when no environment variable is set.

### Deployment Files
- [`deploy/site.env.example`](../deploy/site.env.example) — Copy to `data/site.env` and fill in your real `SITE_URL`, `SESSION_SECRET`, and optional integration keys.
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
