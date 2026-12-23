export function localDate(now: Date) {
	return [now.getFullYear(), String(now.getMonth() + 1).padStart(2, '0'), String(now.getDate()).padStart(2, '0')].join('-');
}

export function greeting(now: Date) {
	const hour = now.getHours();
	const hello = hour < 5 || hour >= 22 ? 'Good night' : hour < 12 ? 'Good morning' : hour < 17 ? 'Good afternoon' : 'Good evening';
	const year = now.getFullYear();
	const today = Date.UTC(year, now.getMonth(), now.getDate());
	const celebrations = [
		{ month: 1, day: 1, name: 'New Year', wish: 'Happy New Year' },
		{ month: 1, day: 26, name: 'Republic Day', wish: 'Happy Republic Day' },
		{ month: 8, day: 15, name: 'Indian Independence Day', wish: 'Happy Independence Day' },
		{ month: 12, day: 25, name: 'Christmas', wish: 'Merry Christmas' }
	];
	const wishes = [];
	for (const event of celebrations) {
		const eventYear = event.month === 1 && now.getMonth() === 11 ? year + 1 : year;
		const days = (Date.UTC(eventYear, event.month - 1, event.day) - today) / 86400000;
		if (days === 0) return hello + '! ' + event.wish + '!';
		if (days > 0 && days <= 7) wishes.push(event.name + ' is ' + (days === 1 ? 'tomorrow' : days + ' days away') + '.');
	}
	return [hello + '!', ...wishes].join(' ');
}

export type Post = {
	title: string;
	slug: string;
	excerpt: string;
	likes: number;
	publishedAt: string | null;
	createdAt: string;
};

export function featuredFirst(recent: Post[]) {
	const posts = recent.slice(0, 5);
	const best = posts.reduce((index, post, i) => post.likes > posts[index].likes ? i : index, 0);
	if (best > 0) posts.unshift(...posts.splice(best, 1));
	return posts;
}
