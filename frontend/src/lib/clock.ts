import { readable } from 'svelte/store';

export const clock = readable(new Date(), (set) => {
	const refresh = () => set(new Date());
	refresh();
	const timer = setInterval(refresh, 60_000);
	document.addEventListener('visibilitychange', refresh);
	return () => {
		clearInterval(timer);
		document.removeEventListener('visibilitychange', refresh);
	};
});
