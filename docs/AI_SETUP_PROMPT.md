# One-Prompt AI Customization Guide

If you don't want to edit files manually, copy the prompt below, replace the bracketed details with your own information, and paste it into any AI coding assistant inside this repository.

```text
Personalize this entire portfolio website prototype for me using the details below.

My Details:
- Full Name / Brand: [Your Full Name]
- Role / Title: [e.g., Full-Stack Developer / Designer / Student]
- Tagline: [e.g., Software Developer | Web & Automation]
- Domain: [e.g., yourname.com]
- Public Email: [e.g., hello@yourname.com]
- Country / Jurisdiction (for Terms page): [e.g., India / United States / United Kingdom]
- Social Links:
  - GitHub: [https://github.com/your-handle]
  - LinkedIn: [https://www.linkedin.com/in/your-handle/]
  - X / Twitter: [https://x.com/your-handle]
- Short Bio (2-3 sentences): [Write a short introduction about yourself]
- Skills: [e.g., Rust, Python, JavaScript, Svelte, SQLite, Linux]
- Interests / Hobbies: [e.g., Open source, reading, music, gaming]
- Blog Categories: [e.g., Web Development, Tutorials, Projects, Notes]
- Public Access: [Yes, allow visitors without login / No, keep login required]

Tasks:
1. Update `frontend/src/lib/site.config.ts` with all my details, bio, services, highlights, skills, interests, and social links.
2. Update `<title>` and `<meta name="description">` in `frontend/src/app.html`.
3. Update default `displayName`, `replyEmail`, and `blogCategories` in `src/db.rs`.
4. Replace remaining `Your Name`, `example.com`, and `contact@example.com` defaults in `src/config.rs`, `src/integrations.rs`, `src/handlers/admin.rs`, `src/handlers/auth.rs`, `src/handlers/blogs.rs`, `src/handlers/contact.rs`, `src/handlers/newsletter.rs`, and `deploy/`.
5. If I requested public access without login, add the public routes (`/`, `/about`, `/projects`, `/blogs`, `/courses`, `/contact`) to `PUBLIC_PATHS` in `frontend/src/routes/+layout.svelte`.
6. Review `frontend/src/routes/about/+page.svelte` and the policy pages to ensure they read naturally for my profile.
7. Run `bun test tests/home.test.ts` and `cd frontend && bun run build` to verify everything builds cleanly.
```

> **Tip:** Never paste secret passwords, API keys, or private SSH keys into an AI prompt. Put those directly into `data/site.env` on your computer or server.
