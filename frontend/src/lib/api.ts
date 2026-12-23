export async function api<T = any>(path: string, options: RequestInit = {}): Promise<T> {
	const headers = new Headers(options.headers || {});
	if (options.body && !(options.body instanceof FormData) && !headers.has('Content-Type')) {
		headers.set('Content-Type', 'application/json');
	}
	let signal = options.signal;
	if (!options.method || options.method === 'GET') {
		const timeout = AbortSignal.timeout(15000);
		signal = signal ? AbortSignal.any([signal, timeout]) : timeout;
	}
	const res = await fetch(path, {
		...options,
		signal,
		headers,
		credentials: 'include'
	});
	const contentType = res.headers.get('content-type') || '';
	const data = contentType.includes('application/json') ? await res.json() : await res.text();
	if (!res.ok) {
		const msg = typeof data === 'object' && data?.error ? data.error : `Request failed (${res.status})`;
		throw new Error(msg);
	}
	return data as T;
}

export function formatDate(iso?: string | null): string {
	if (!iso) return '—';
	const d = new Date(iso);
	if (Number.isNaN(d.getTime())) return iso;
	return d.toLocaleDateString('en-US', { year: 'numeric', month: 'short', day: 'numeric' });
}
