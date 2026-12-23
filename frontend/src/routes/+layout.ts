export const ssr = false;
export const prerender = false;

import type { LayoutLoad } from './$types';

export const load: LayoutLoad = async ({ fetch }) => {
	try {
		const response = await fetch('/api/auth/session', { cache: 'no-store', signal: AbortSignal.timeout(10000) });
		if (response.ok) {
			const session = await response.json();
			if (session.loggedIn) return { sessionUser: session.user };
		}
	} catch {
		// Public routes remain available when the session endpoint is offline.
	}
	return { sessionUser: null };
};
