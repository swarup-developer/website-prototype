# Integrations & Connected Services Guide

Every third-party integration in this prototype is **optional**. Turn on only the ones you need.

> **Security Reminder:** Never commit API keys, passwords, or `.env` files to GitHub. Store secrets in `data/site.env` on your server (which is already ignored by `.gitignore`) or in GitHub Actions Secrets.

---

## 1. SMTP Email (Newsletter, Contact Replies & Password Resets)

SMTP lets your site send:
- Contact form replies from the Admin Console
- Welcome / unsubscribe / broadcast newsletter emails
- Admin password reset links

### Where to Configure
You can configure SMTP **either** in `data/site.env` (takes priority) **or** in **Admin Dashboard → Settings → SMTP Email**.

```env
SMTP_HOST=smtp.example.com
SMTP_PORT=465
SMTP_SECURE=true
SMTP_USER=contact@example.com
SMTP_PASS=your-smtp-password-or-app-password
```

- Use port `465` with `SMTP_SECURE=true` for implicit TLS/SSL.
- Use port `587` with `SMTP_SECURE=false` for STARTTLS.
- Works with any standard SMTP provider (self-hosted mail servers, Zoho, Brevo, Resend SMTP, Fastmail, Gmail App Passwords, etc.).

---

## 2. Google Sign-In (Option A: Direct Google OAuth 2.0)

Lets users sign in using their Google account directly through your Rust backend.

### Setup Steps
1. Open [Google Cloud Console](https://console.cloud.google.com/) and create or select a project.
2. Go to **APIs & Services → OAuth consent screen** and configure your app name and email.
3. Go to **APIs & Services → Credentials → Create Credentials → OAuth client ID**.
4. Choose **Web application**.
5. Under **Authorized redirect URIs**, add:
   - Production: `https://your-domain.com/api/auth/google/callback`
   - Local testing: `http://127.0.0.1:8096/api/auth/google/callback`
6. Add the generated credentials to `data/site.env`:
   ```env
   GOOGLE_CLIENT_ID=your-client-id.apps.googleusercontent.com
   GOOGLE_CLIENT_SECRET=your-client-secret
   ```
7. Restart the server. The login page automatically detects that Google Sign-In is enabled via `/api/auth/google/status`.

---

## 3. Google Sign-In (Option B: Supabase Auth)

An alternative way to enable Google Sign-In using a free [Supabase](https://supabase.com/) project — configured right from the Admin Dashboard.

### Setup Steps
1. Create a project in Supabase.
2. Go to **Authentication → Providers → Google**, toggle it on, and paste your Google OAuth Client ID & Secret (with Supabase's callback URL added in Google Cloud Console).
3. Go to **Authentication → URL Configuration** and add `https://your-domain.com/login` (and `http://127.0.0.1:8096/login` for local testing) to **Redirect URLs**.
4. In your website's **Admin Dashboard → Settings → Supabase**, enter:
   - **Supabase Project URL** (e.g., `https://your-project.supabase.co`)
   - **Publishable / Anon Key**
   - *(Optional)* **Secret Key** (stored server-side only; never sent to browsers)
5. Save settings and click **Test Supabase Connection**.

---

## 4. Razorpay Payments (Paid Courses, INR)

Enables automatic payment links and server-side payment verification for courses on `/courses`.

### Setup Steps
1. Create an account at [Razorpay](https://razorpay.com/).
2. Generate API keys in **Settings → API Keys** (use **Test Mode** keys first while testing!).
3. Add them to `data/site.env`:
   ```env
   RAZORPAY_KEY_ID=rzp_test_xxxxxxxxxxxxx
   RAZORPAY_KEY_SECRET=xxxxxxxxxxxxxxxxxxxxxx
   ```
4. Restart the server.
5. In **Admin Dashboard → Courses**, create a course with a price greater than `0`.

> Note: Razorpay keys are read from environment variables (`RAZORPAY_KEY_ID` and `RAZORPAY_KEY_SECRET`) at runtime. Update the Refund Policy and Terms pages to match your own business policy before accepting real payments.

---

## 5. GitHub Actions Automatic Deployment (Optional)

The workflow [`.github/workflows/deploy.yml`](../.github/workflows/deploy.yml) runs on every push to `main`:
1. Builds the Svelte 5 frontend with Bun.
2. Compiles the Rust release binary (`website-prototype`).
3. If deployment secrets are present, uploads the binary and `frontend/build/` over SSH and restarts `website-prototype.service` **without touching `data/`**.

### Required Secrets (for auto-deploy)
Go to your GitHub repo → **Settings → Secrets and variables → Actions**:
- **Secrets:**
  - `DEPLOY_SSH_KEY` — Private SSH key matching an authorized key on your server
  - `DEPLOY_HOST` — Server hostname or IP address
  - `DEPLOY_USER` — SSH username on the server
- **Variables (optional):**
  - `DEPLOY_APP_DIR` — Install path on your server (defaults to `/opt/website-prototype`)

To run only CI build checks without auto-deploy, simply leave those secrets unset.
