/**
 * Central Website Configuration
 * ---------------------------------------------------------------------------
 * Edit THIS single file to personalize almost every visible text element on
 * your website — name, domain, tagline, social links, homepage cards, About
 * page, page subtitles, and legal/policy details.
 *
 * After editing, rebuild the frontend:
 *   cd frontend && bun run build
 */

export const siteConfig = {
	// ---- Identity & Branding ----
	name: 'Your Name',
	role: 'Software Developer',
	tagline: 'Software Developer | Web & Accessibility',
	domain: 'example.com',
	url: 'https://example.com',
	email: 'contact@example.com',
	jurisdiction: 'your country or jurisdiction',

	// ---- Social Links (remove any entry you don't use) ----
	socials: [
		{ label: 'GitHub', href: 'https://github.com/your-username' },
		{ label: 'LinkedIn', href: 'https://www.linkedin.com/in/your-username/' },
		{ label: 'X / Twitter', href: 'https://x.com/your-username' }
	],

	// ---- Home Page ----
	home: {
		heroDescription:
			'Building fast, practical, and accessible software that makes the digital world simpler and easier for everyone.',
		welcomeTitle: 'Welcome to My Website',
		welcomeBody:
			'I am a developer who loves turning ideas into reliable, easy-to-use applications. I focus on clean code, thoughtful performance, and inclusive design so every visitor has a smooth experience.',
		servicesTitle: 'What I Do',
		services: [
			{
				title: 'Web Development',
				description:
					'Designing and building fast, responsive websites powered by Rust, Svelte 5, and SQLite.'
			},
			{
				title: 'System Automation',
				description:
					'Writing scripts and practical tools that automate repetitive tasks and streamline everyday workflows.'
			},
			{
				title: 'Accessibility & UX',
				description:
					'Crafting inclusive software with semantic HTML, keyboard navigation, and screen-reader-friendly interfaces.'
			}
		],
		connectTitle: "Let's Connect",
		connectDescription:
			'Have a project in mind, want to collaborate, or just want to say hello? Feel free to send a message anytime.'
	},

	// ---- About Page ----
	about: {
		intro:
			'I am a software developer passionate about creating reliable, user-friendly, and accessible digital products. I enjoy learning how systems work under the hood and building tools that solve everyday problems.',
		backgroundTitle: 'Background & Journey',
		backgroundBody:
			'I started programming out of curiosity about how computers and websites run. Over time, that curiosity grew into hands-on experience across backend services, modern web interfaces, automation scripts, and accessible design.',
		highlights: [
			{ label: 'Focus', value: 'Full-stack web development, automation, and accessible software' },
			{ label: 'Backend', value: 'Rust (Axum), SQLite, REST APIs' },
			{ label: 'Frontend', value: 'Svelte 5, SvelteKit, TypeScript, CSS' },
			{ label: 'Accessibility', value: 'Keyboard navigation, semantic HTML, and screen-reader-friendly UI' }
		],
		skills: [
			{ category: 'Programming Languages', items: 'Rust, Python, JavaScript, TypeScript' },
			{ category: 'Web Development', items: 'Svelte 5, SvelteKit, Axum, HTML, CSS' },
			{ category: 'Databases & Infrastructure', items: 'SQLite, Linux, Caddy/Nginx, Cloud Hosting' },
			{ category: 'Tools & Workflow', items: 'Git, GitHub Actions, Automated Testing' }
		],
		interests: [
			{ title: 'Reading & Learning', detail: 'Exploring technical books, articles, and new ideas.' },
			{ title: 'Open Source', detail: 'Building and sharing useful tools with the developer community.' },
			{ title: 'Creative Projects', detail: 'Experimenting with side projects, design, and productivity tools.' }
		]
	},

	// ---- Page Subtitles & Messages ----
	pages: {
		blogsSubtitle: 'Articles, tutorials, and notes on software development, automation, and accessibility.',
		projectsSubtitle: 'A collection of apps, open-source tools, and experiments I have built.',
		coursesSubtitle: 'Structured guides and hands-on courses to help you learn practical skills.',
		contactSubtitle: 'Questions, feedback, or collaboration ideas? Send a note using the form below.',
		contactSuccess: 'Your message has been received. Thank you for reaching out — I will get back to you soon.',
		loginSubtitle: 'Sign in to access your account and manage your content.',
		signupSubtitle: 'Create a free account to participate and manage your profile.'
	}
};
