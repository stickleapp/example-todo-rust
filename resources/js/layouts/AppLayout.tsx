import { usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import type { SharedProps } from '../types';

export default function AppLayout({ children }: { children: ReactNode }) {
    const { name } = usePage<SharedProps>().props;
    const { toast } = usePage().flash;

    return (
        <div className="min-h-screen bg-zinc-50 text-zinc-900">
            <div className="mx-auto flex max-w-xl flex-col gap-6 px-6 py-12">
                <header className="text-lg font-semibold">{name}</header>
                {typeof toast === 'string' && (
                    <div role="status" className="rounded-md bg-emerald-50 px-4 py-3 text-sm text-emerald-800">
                        {toast}
                    </div>
                )}
                {children}
            </div>
        </div>
    );
}
