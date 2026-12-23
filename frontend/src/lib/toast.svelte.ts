export type ToastItem = {
	id: number;
	kind: 'success' | 'error' | 'info';
	message: string;
};

let nextId = 1;
export const toasts = $state<ToastItem[]>([]);

export function pushToast(kind: ToastItem['kind'], message: string) {
	const id = nextId++;
	toasts.push({ id, kind, message });
	setTimeout(() => {
		const idx = toasts.findIndex((t) => t.id === id);
		if (idx !== -1) toasts.splice(idx, 1);
	}, 4000);
}

export const toastSuccess = (msg: string) => pushToast('success', msg);
export const toastError = (msg: string) => pushToast('error', msg);
export const toastInfo = (msg: string) => pushToast('info', msg);
