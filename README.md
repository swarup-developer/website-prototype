# Portfolio Website Prototype

A complete, lightweight, and **accessibility-first portfolio website prototype** that anyone can customize and deploy as their own personal site.

Built with **Rust (`axum` + `rusqlite`)**, **SQLite**, and **Svelte 5 (SvelteKit static build)** — no external database server required, fast on any small VPS or computer, and packed with a full Admin Console, blog engine, project showcase, courses with optional payments, newsletter, contact messaging, and optional Google Sign-In.

> **This repository is a clean, sanitized template.** No private keys, passwords, database files, or personal data are included. You configure everything yourself.

---

## Table of Contents

- [What's Included](#whats-included)
- [Part 1: Guide for Non-Technical Users](#part-1-guide-for-non-technical-users)
- [Part 2: Guide for Technical Users](#part-2-guide-for-technical-users)
- [What Is Connected (Integrations Overview)](#what-is-connected-integrations-overview)
- [Customizing the Website for Yourself](#customizing-the-website-for-yourself)
- [Making Pages Public vs. Login-Required](#making-pages-public-vs-login-required)
- [CLI Commands (Admin & Password Recovery)](#cli-commands-admin--password-recovery)
- [Environment Variables Reference](#environment-variables-reference)
- [Deploying to a Server](#deploying-to-a-server)
- [Project Structure](#project-structure)
- [Security Features & Best Practices](#security-features--best-practices)
- [Troubleshooting](#troubleshooting)
- [Detailed Guides](#detailed-guides)
- [License](#license)

---

## What's Included

### Website Pages
- **Home (`/`)** — Greeting banner, upcoming festival/holiday banner, **Tip of the Day** widget, featured **Top 5 Blog Posts**, and "What I Do" cards.
- **About (`/about`)** — Ready-to-edit introduction, background, skills, and hobbies.
- **Projects (`/projects`)** — Showcase your software, apps, or creative work.
- **Blogs (`/blogs`, `/blogs/[slug]`)** — Full articles with categories, tags, trending tags, search, related & next/previous post navigation, like/dislike feedback, RSS feed (`/api/rss.xml`), and XML sitemap (`/api/sitemap.xml`).
- **Courses (`/courses`)** — Offer free or paid courses with optional **Razorpay** payment links and registration tracking.
- **Contact (`/contact`)** — Contact form that stores conversations in SQLite so you can read and reply directly from the Admin Console.
- **User Accounts (`/signup`, `/login`, `/profile`)** — Community sign-up, email/password sign-in, optional Google Sign-In, profile editing, and password change.
- **Policy Pages** — Privacy Policy, Terms & Conditions, Refund Policy, Shipping & Cancellation Policy, and Accessibility Statement (with automatic copyright year).

### Admin Console (`/admin`)
- Protected with signed HTTP-only session cookies validated against SQLite on every request.
- One-time self-destructing **Initial Setup link** (`/setup?token=...`) to create your first admin account safely.
- **Manage Blogs** (create, edit, approve/reject/draft, categories, tags, slug repair).
- **Manage Projects** and **Courses** (plus view course registrations).
- **Manage Messages** from the Contact form and reply via email (when SMTP is enabled).
- **Manage Newsletter** subscribers and send newsletter updates (with one-click unsubscribe links).
- **Manage Users** (create, edit, reset passwords, delete).
- **File Uploads** stored locally on disk under `data/uploads/` (served at `/uploads`).
- **Backup & Restore** — Export and restore your database and uploads as a ZIP file.
- **Settings** — Update site name, reply email, blog categories, SMTP email settings, and optional Supabase Auth settings right from the browser.

### Accessibility Features
- **Skip to Main Content** link for fast keyboard navigation.
- Semantic HTML landmarks (`header`, `nav`, `main`, `article`, `footer`).
- Visible keyboard focus outlines and `Escape` key menu dismissal.
- ARIA attributes and live regions for menus, daily greetings, and status toast notifications.
- Clean high-contrast layout designed to work smoothly with screen readers on desktop and mobile.

---

## Part 1: Guide for Non-Technical Users

If you don't write code, don't worry! Here is a plain-English overview of how this website works and how you can get your own copy running.

### How This Website Works
Think of this project as a complete website "kit" with two parts:
1. **The Storefront (Frontend):** The pages visitors see — Home, About, Projects, Blogs, Courses, Contact, and the Admin Console.
2. **The Engine (Backend):** A small, fast program that saves your blogs, messages, users, and settings into a single file called a database (`data/site.db`).

Because everything is stored inside the `data/` folder on your own computer or server, **you own 100% of your data** and don't need to pay for a separate database service.

### How to Make Your Own Version (Minimal Effort)
1. **Click "Use this template" or "Fork" on GitHub** (top right of this repository page) to make your own copy under your GitHub account.
2. **Edit just ONE file (`frontend/src/lib/site.config.ts`)** to update your name, tagline, bio, skills, hobbies, email, domain, social links, homepage cards, and policy details — everything updates automatically across the site!
   - *Even easier:* Copy the ready-made prompt in [`docs/AI_SETUP_PROMPT.md`](docs/AI_SETUP_PROMPT.md), fill in your details, and let an AI assistant customize the whole repo for you.
3. **Decide which extra features you actually want:**
   - Want to send emails (newsletters, contact replies, password resets)? Connect an **email service (SMTP)**.
   - Want a **"Sign in with Google"** button? Connect **Google OAuth** or **Supabase Auth**.
   - Want to sell paid courses? Connect **Razorpay** (for INR payments).
   - **Don't need those?** Leave them blank! The core website works without any third-party accounts.
4. **Launch your site:** Ask a developer friend, a freelance setup helper, or follow the step-by-step commands in [Part 2](#part-2-guide-for-technical-users) on any affordable Linux VPS (such as Oracle Cloud Free Tier, DigitalOcean, Hetzner, or Linode).
5. **Manage everything without touching code:** Once your site is running, open `/setup?token=...` (your one-time setup link) to create your Admin account. From then on, you can write blogs, add projects, create courses, answer messages, upload files, send newsletters, and download backups straight from the **Admin Console (`/admin/dashboard`)**!

### What You Should Prepare Before Launching
- A **domain name** (for example, `yourname.com`) — optional if you just want to test locally.
- Your **display name**, **tagline**, **short bio**, and **social media links** (GitHub, LinkedIn, X/Twitter, etc.).
- Your **contact email** (for example, `contact@yourname.com`).
- *(Optional)* Accounts for any connected services you plan to turn on — see [`docs/INTEGRATIONS.md`](docs/INTEGRATIONS.md).

---

## Part 2: Guide for Technical Users

### Architecture

```text
Browser
  │
  ▼
Reverse Proxy (Caddy / Nginx with HTTPS)   [optional for local dev]
  │
  ▼
Rust Binary (`website-prototype`, Axum on 127.0.0.1:8096)
  ├── /api/*        → REST API (Auth, Blogs, Projects, Courses, Contact, Newsletter, Admin, Feeds)
  ├── /uploads/*    → Local uploaded files (`./data/uploads`)
  └── /*            → Static Svelte 5 / SvelteKit SPA (`./frontend/build`)
  │
  ▼
SQLite Database (`./data/site.db`, WAL mode, bundled via rusqlite)
```

### Prerequisites
- **Rust** (stable toolchain via [rustup](https://rustup.rs/))
- **Bun** ([bun.sh](https://bun.sh/)) — to build the Svelte 5 static frontend (the backend server itself runs 100% on Rust, with no Node.js runtime required)
- **OpenSSL** (optional, to generate a random `SESSION_SECRET`)

### Quick Start (Local Development)

> **Fastest option:** Run the interactive setup script after cloning:
> ```bash
> chmod +x setup.sh && ./setup.sh
> ```
> It creates `data/site.env` with a fresh random `SESSION_SECRET`, optionally personalizes your name/domain/email in `site.config.ts`, `app.html`, and `db.rs`, and can build the frontend for you.

Or do it step by step:

1. **Clone the repository:**
   ```bash
   git clone https://github.com/your-username/website-prototype.git
   cd website-prototype
   ```

2. **Create your local environment file (optional for basic testing, required for persistent sessions):**
   ```bash
   mkdir -p data
   cp deploy/site.env.example data/site.env
   ```
   Edit `data/site.env` for local HTTP:
   ```env
   SITE_URL=http://127.0.0.1:8096
   ALLOWED_ORIGIN=http://127.0.0.1:8096
   COOKIE_SECURE=false
   SESSION_SECRET=<output of: openssl rand -hex 32>
   ```

3. **Build the Svelte 5 static frontend:**
   ```bash
   cd frontend
   bun install
   bun run build
   cd ..
   ```

4. **Build and run the Rust server:**
   ```bash
   # Load environment variables from data/site.env into your shell
   set -a && source data/site.env && set +a
   cargo run --release
   ```
   Open `http://127.0.0.1:8096` in your browser!

   > **Frontend Hot-Reload Development:** Run the Rust backend on port `8096` in one terminal, and run `cd frontend && bun run dev` in another. Vite (`frontend/vite.config.ts`) automatically proxies `/api` and `/uploads` to `http://127.0.0.1:8096`.

5. **Create your first Admin account:**
   Option A — **One-time browser setup link** (recommended):
   ```bash
   set -a && source data/site.env && set +a
   ./target/release/website-prototype --create-setup-link
   ```
   Open the printed `SETUP_URL` in your browser, fill out the form, and the setup link permanently locks itself.

   Option B — **Direct CLI creation:**
   ```bash
   ./target/release/website-prototype --create-admin admin@example.com "YourStrongPassword" "Your Name"
   ```

6. **Run the frontend tests (if desired):**
   ```bash
   bun test tests/home.test.ts
   ```

---

## What Is Connected (Integrations Overview)

All third-party integrations are **100% optional**. The website runs fine without them until you add your own credentials.

| Service | Purpose | Required? | Where to Configure |
| --- | --- | --- | --- |
| **SQLite** | Stores users, blogs, projects, courses, messages, newsletter, settings | Built-in | Automatic at `DB_PATH` (`./data/site.db`) |
| **Local Disk Uploads** | Stores uploaded images/files | Built-in | Automatic at `UPLOAD_DIR` (`./data/uploads`) |
| **SMTP Email** | Newsletter emails, contact replies, password reset links | Optional | Env vars **or** Admin Dashboard → Settings |
| **Google OAuth 2.0 (Direct)** | "Sign in with Google" button | Optional | Env vars (`GOOGLE_CLIENT_ID`, `GOOGLE_CLIENT_SECRET`) |
| **Supabase Auth** | Alternative "Sign in with Google" flow | Optional | Admin Dashboard → Settings |
| **Razorpay** | Payment links & verification for paid courses (INR) | Optional | Env vars (`RAZORPAY_KEY_ID`, `RAZORPAY_KEY_SECRET`) |
| **GitHub Actions (SSH)** | Automatic build & deploy on push to `main` | Optional | GitHub Repo Secrets & Variables |

For full step-by-step instructions on connecting each service, see **[`docs/INTEGRATIONS.md`](docs/INTEGRATIONS.md)**.

---

## Customizing the Website for Yourself

All major visible text (name, tagline, social links, homepage cards, About page, page subtitles, and policy details) is centralized in a **single config file**:

- **[`frontend/src/lib/site.config.ts`](frontend/src/lib/site.config.ts)** — Edit this file and rebuild (`cd frontend && bun run build`).

For backend defaults (emails, RSS feed, starter blog categories, and daily tips), see **[`docs/CUSTOMIZATION.md`](docs/CUSTOMIZATION.md)**. For a copy-paste prompt that customizes everything automatically, see **[`docs/AI_SETUP_PROMPT.md`](docs/AI_SETUP_PROMPT.md)**.

---

## Making Pages Public vs. Login-Required

By default, this prototype requires visitors to sign in before viewing pages like Home, About, Blogs, Projects, Courses, and Contact (only login, signup, setup, admin, and policy pages are unauthenticated).

If you want your portfolio to be **open to everyone without logging in**:
1. Open `frontend/src/routes/+layout.svelte`.
2. Either add the routes you want public to the `PUBLIC_PATHS` array (e.g., `'/'`, `'/about'`, `'/projects'`, `'/blogs'`, `'/courses'`, `'/contact'`), **or** remove the redirect `$effect` that sends guests to `/login` and adjust the `<main>` guard (`{#if isPublicPath || sessionUser}`).
3. Rebuild the frontend (`cd frontend && bun run build`).

---

## CLI Commands (Admin & Password Recovery)

Run these commands from your project directory (with `DB_PATH` / `SITE_URL` set if different from defaults):

```bash
# Generate a one-time initial setup link (only works before any admin exists)
./target/release/website-prototype --create-setup-link

# Create or promote an admin user
./target/release/website-prototype --create-admin you@example.com "YourStrongPassword" "Your Name"

# Reset an existing user's password
./target/release/website-prototype --reset-password you@example.com "NewStrongPassword"
```

---

## Environment Variables Reference

See [`deploy/site.env.example`](deploy/site.env.example) for a ready-to-copy template.

| Variable | Default | Description |
| --- | --- | --- |
| `PORT` | `8096` | TCP port the Rust server listens on |
| `BIND_ADDR` | `127.0.0.1` | Bind IP address (keep `127.0.0.1` behind a reverse proxy) |
| `DB_PATH` | `./data/site.db` | Path to the SQLite database file |
| `STATIC_DIR` | `./frontend/build` | Path to the built SvelteKit static files |
| `UPLOAD_DIR` | `./data/uploads` | Directory for uploaded files |
| `SITE_URL` | `https://example.com` | Public base URL (used in OAuth callbacks, emails, RSS, sitemap) |
| `ALLOWED_ORIGIN` | Same as `SITE_URL` | Allowed origin configuration |
| `COOKIE_SECURE` | `true` for `https://` | Set to `false` for local HTTP testing |
| `SESSION_SECRET` | Random ephemeral | **Set in production!** 64 random hex chars (`openssl rand -hex 32`) |
| `SMTP_HOST` | *(none)* | SMTP server hostname |
| `SMTP_PORT` | `465` | SMTP server port (`465` for SSL/TLS, `587` for STARTTLS) |
| `SMTP_SECURE` | `true` | Enable TLS/SSL for SMTP |
| `SMTP_USER` | *(none)* | SMTP username |
| `SMTP_PASS` | *(none)* | SMTP password / app password |
| `RAZORPAY_KEY_ID` | *(none)* | Razorpay API Key ID (required for paid courses) |
| `RAZORPAY_KEY_SECRET` | *(none)* | Razorpay API Key Secret |
| `GOOGLE_CLIENT_ID` | *(none)* | Direct Google OAuth 2.0 Client ID |
| `GOOGLE_CLIENT_SECRET` | *(none)* | Direct Google OAuth 2.0 Client Secret |

> **Important:** Note that `RAZORPAY_*` and direct `GOOGLE_CLIENT_*` credentials are read from environment variables at runtime, whereas SMTP settings fall back to values saved in the Admin Dashboard if not set in the environment. Always keep real secrets in `data/site.env` (which is git-ignored) and **never commit secrets to Git**.

---

## Deploying to a Server

### Option 1: Linux Server with `systemd` + Caddy (Recommended)
1. Upload or clone the repository to `/opt/website-prototype` on your Linux server.
2. Build the frontend (`cd frontend && bun install && bun run build`) and backend (`cargo build --release`).
3. Create `/opt/website-prototype/data/site.env` from `deploy/site.env.example` and fill in `SITE_URL`, `SESSION_SECRET`, and any optional integration keys.
4. Copy `deploy/website-prototype.service` to `/etc/systemd/system/website-prototype.service`, update `User`, paths, and `SITE_URL`, then run:
   ```bash
   sudo systemctl daemon-reload
   sudo systemctl enable --now website-prototype.service
   sudo systemctl status website-prototype.service
   ```
5. Put a reverse proxy in front for automatic HTTPS. Ready-to-copy configs are included in [`deploy/Caddyfile.example`](deploy/Caddyfile.example) and [`deploy/nginx.conf.example`](deploy/nginx.conf.example). Example **Caddyfile**:
   ```caddy
   example.com {
       reverse_proxy 127.0.0.1:8096
   }
   ```
6. Run `./target/release/website-prototype --create-setup-link` and open the URL to create your admin account.

### Option 2: Automatic Deploy with GitHub Actions
The included workflow [`.github/workflows/deploy.yml`](.github/workflows/deploy.yml) automatically builds both frontend and backend on every push to `main`. If you add these GitHub repository secrets (**Settings → Secrets and variables → Actions**), it will also upload the compiled binary and frontend to your server and restart the service without touching `data/`:
- `DEPLOY_SSH_KEY` — Private SSH key for your server
- `DEPLOY_HOST` — Server domain or IP (e.g., `server.example.com`)
- `DEPLOY_USER` — SSH username
- *(Optional Variable)* `DEPLOY_APP_DIR` — Remote app directory (defaults to `/opt/website-prototype`)

If those secrets are not configured, the workflow still runs the build check cleanly and skips the SSH deploy step.

---

## Project Structure

```text
website-prototype/
├── Cargo.toml                         # Rust dependencies & release profile
├── CONTRIBUTING.md                    # Contribution guide
├── LICENSE                            # MIT License
├── README.md                          # This guide
├── SECURITY.md                        # Security reporting & checklist
├── setup.sh                           # Interactive local setup helper
├── deploy/
│   ├── Caddyfile.example              # Ready-to-copy Caddy HTTPS proxy config
│   ├── nginx.conf.example             # Ready-to-copy Nginx proxy config
│   ├── site.env.example               # Example environment variables (no secrets)
│   └── website-prototype.service      # systemd unit template
├── docs/
│   ├── AI_SETUP_PROMPT.md             # Copy-paste prompt for automatic customization
│   ├── CUSTOMIZATION.md               # Checklist to rebrand the site as your own
│   └── INTEGRATIONS.md                # Setup guide for SMTP, Google, Supabase, Razorpay
├── .github/workflows/
│   └── deploy.yml                     # Build & optional SSH deploy pipeline
├── src/                               # Rust (Axum + rusqlite) backend
│   ├── main.rs                        # Router, CLI utilities, server bootstrap
│   ├── config.rs                      # Environment variable loading
│   ├── db.rs                          # SQLite schema & default settings
│   ├── auth.rs                        # Password hashing (PBKDF2) & HMAC session cookies
│   ├── integrations.rs                # SMTP mailer & Razorpay API client
│   ├── util.rs                        # Helpers (IDs, timestamps, slugs, etc.)
│   └── handlers/
│       ├── admin.rs                   # Users, settings, uploads, ZIP backup/restore
│       ├── auth.rs                    # Login, signup, reset, Google/Supabase OAuth, setup
│       ├── blogs.rs                   # Blog CRUD, feedback, RSS & sitemap XML
│       ├── contact.rs                 # Contact form & admin replies
│       ├── courses.rs                 # Courses & Razorpay payment link flow
│       ├── daily.rs                   # Tip of the Day & festival greeting endpoints
│       ├── newsletter.rs              # Subscribe, unsubscribe & newsletter sender
│       ├── projects.rs                # Project showcase CRUD
│       └── tips.rs                    # Public tip endpoint
├── frontend/                          # Svelte 5 (SvelteKit static adapter)
│   ├── package.json
│   ├── vite.config.ts                 # Dev proxy for /api and /uploads
│   └── src/
│       ├── app.html                   # Page title & meta description
│       ├── app.css                    # Global styles & design tokens
│       ├── lib/                       # site.config.ts, API helper, clock, toast store, shared components
│       └── routes/                    # All pages (+layout, home, about, blogs, admin, etc.)
└── tests/
    └── home.test.ts                   # Frontend helper test
```

---

## Security Features & Best Practices

- **Salted password hashing** (`PBKDF2`) — plain-text passwords are never stored.
- **Signed HTTP-only session cookies** (`HMAC`) — verified against SQLite on every admin endpoint.
- **Self-destructing initial setup link** — permanently locked once the first admin account is created.
- **Sanitized HTML rendering** via `ammonia` on the backend.
- **Secret masking** in `/api/settings` — saved secrets are returned as `"********"` and never exposed to the browser.
- **Strict `.gitignore`** — ignores `/data`, `*.db*`, `*.env`, `.env`, `/target`, and build artifacts.

Always:
- Generate a strong random `SESSION_SECRET` before going live.
- Use HTTPS in production so `COOKIE_SECURE=true` protects sessions.
- Never commit `data/site.env`, `*.db`, SSH keys, or API credentials.

---

## Troubleshooting

- **I get logged out every time the server restarts:**
  Set a persistent `SESSION_SECRET` in `data/site.env` and make sure it is loaded before starting the binary.
- **Login succeeds but immediately bounces back to `/login` locally:**
  Make sure `COOKIE_SECURE=false` when testing on `http://127.0.0.1` (plain HTTP). Browsers reject `Secure` cookies over HTTP.
- **`/api/health` returns OK but pages return 404:**
  Build the frontend first (`cd frontend && bun run build`) so `frontend/build/index.html` exists, or verify `STATIC_DIR`.
- **Emails aren't sending:**
  Check `SMTP_HOST`, `SMTP_PORT` (`465` for TLS, `587` for STARTTLS), `SMTP_USER`, `SMTP_PASS`, and `SMTP_SECURE`. Many providers (like Gmail) require an **App Password**.
- **Setup link says "permanently completed and locked":**
  An admin account already exists in `data/site.db`. Use `--reset-password` instead of `--create-setup-link`.
- **Need to start completely fresh locally:**
  Stop the server, remove `data/site.db*`, restart, and run `--create-setup-link`.

---

## Detailed Guides

- **[`docs/AI_SETUP_PROMPT.md`](docs/AI_SETUP_PROMPT.md)** — Ready-to-paste prompt to personalize the entire site in seconds.
- **[`docs/CUSTOMIZATION.md`](docs/CUSTOMIZATION.md)** — Single-file config guide & checklist for every part of the site.
- **[`docs/INTEGRATIONS.md`](docs/INTEGRATIONS.md)** — Step-by-step setup for SMTP Email, Google OAuth, Supabase Auth, Razorpay, and GitHub Actions.
- **[`CONTRIBUTING.md`](CONTRIBUTING.md)** & **[`SECURITY.md`](SECURITY.md)** — Contribution and security guidelines.

---

## License

This project is released under the [MIT License](LICENSE). You are free to use, modify, and publish your own website built from this prototype.
