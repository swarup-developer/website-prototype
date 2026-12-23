import { expect, test } from 'bun:test';
import { featuredFirst, greeting, localDate } from '../frontend/src/lib/home';

test('greetings follow the visitor’s local hour', () => {
	for (const [hour, phrase] of [[4, 'night'], [5, 'morning'], [12, 'afternoon'], [17, 'evening'], [22, 'night']] as const) {
		expect(greeting(new Date(2026, 5, 1, hour))).toBe('Good ' + phrase + '!');
	}
});

test('local calendar rolls over at midnight and counts down to the next year', () => {
	const eve = new Date(2026, 11, 31, 23, 59);
	expect(localDate(eve)).toBe('2026-12-31');
	expect(greeting(eve)).toContain('New Year is tomorrow');
	eve.setMinutes(60);
	expect(localDate(eve)).toBe('2027-01-01');
	expect(greeting(eve)).toContain('Happy New Year!');
	expect(greeting(new Date(2026, 11, 25))).toContain('Merry Christmas!');
});

test('feature the first highest-rated post in the newest five and preserve other dates', () => {
	const recent = [0, 3, 5, 5, 2, 99].map((likes, i) => ({
		likes, slug: String(i), title: '', excerpt: '', publishedAt: null, createdAt: ''
	}));
	expect(featuredFirst(recent).map(post => post.slug)).toEqual(['2', '0', '1', '3', '4']);
	expect(featuredFirst([])).toEqual([]);
	expect(featuredFirst(recent.slice(0, 1))).toEqual([recent[0]]);
});
