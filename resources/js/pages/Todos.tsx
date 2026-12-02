import { Form, Link, usePage } from '@inertiajs/react';

import AppLayout from '../layouts/AppLayout';
import type { SharedProps } from '../types';

interface Todo {
    id: number;
    title: string;
    completed_at: string | null;
}

export default function Todos({ todos, loginLink }: { todos: Todo[]; loginLink: string | null }) {
    const { user } = usePage<SharedProps>().props.auth;

    return (
        <AppLayout>
            <Form action="/todos" method="post" resetOnSuccess className="flex flex-col gap-2">
                {({ errors, processing }) => (
                    <>
                        <div className="flex gap-2">
                            <input
                                name="title"
                                placeholder="What needs doing?"
                                className="grow rounded-md border border-zinc-300 bg-white px-3 py-2 text-sm"
                            />
                            <button
                                type="submit"
                                disabled={processing}
                                className="rounded-md bg-zinc-900 px-4 py-2 text-sm font-medium text-white disabled:opacity-50"
                            >
                                Add
                            </button>
                        </div>
                        {errors.title && <p className="text-sm text-red-600">{errors.title}</p>}
                    </>
                )}
            </Form>

            <ul className="flex flex-col divide-y divide-zinc-200 rounded-lg border border-zinc-200 bg-white">
                {todos.length === 0 && (
                    <li className="px-4 py-6 text-center text-sm text-zinc-500">Nothing to do yet.</li>
                )}
                {todos.map((todo) => (
                    <li key={todo.id} className="flex items-center gap-3 px-4 py-3">
                        <Link
                            href={`/todos/${todo.id}`}
                            method="patch"
                            data={{ completed: !todo.completed_at }}
                            preserveScroll
                            as="button"
                            aria-label={todo.completed_at ? 'Mark as not done' : 'Mark as done'}
                            className={`size-5 shrink-0 rounded-full border ${todo.completed_at ? 'border-emerald-600 bg-emerald-600' : 'border-zinc-400'}`}
                        />
                        <span className={`grow text-sm ${todo.completed_at ? 'text-zinc-400 line-through' : ''}`}>
                            {todo.title}
                        </span>
                        <Link
                            href={`/todos/${todo.id}`}
                            method="delete"
                            preserveScroll
                            as="button"
                            className="text-xs text-zinc-400 hover:text-red-600"
                        >
                            Delete
                        </Link>
                    </li>
                ))}
            </ul>

            <footer className="flex flex-col gap-3 text-sm text-zinc-500">
                {loginLink && (
                    <div className="flex flex-col gap-1">
                        <span>
                            You're using a guest account. Bookmark this link to get back to your list on any device:
                        </span>
                        <input
                            readOnly
                            value={loginLink}
                            className="rounded-md border border-zinc-200 bg-white px-2 py-1 text-xs"
                            onFocus={(event) => event.target.select()}
                        />
                    </div>
                )}
                <div className="flex items-center justify-between">
                    <span>{user?.email ?? 'Guest'}</span>
                    <Link href="/logout" method="post" as="button" className="underline underline-offset-4">
                        Log out
                    </Link>
                </div>
            </footer>
        </AppLayout>
    );
}
