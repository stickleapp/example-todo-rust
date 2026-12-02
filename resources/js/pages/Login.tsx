import { Form } from '@inertiajs/react';

import AppLayout from '../layouts/AppLayout';

export default function Login() {
    return (
        <AppLayout>
            <section className="flex flex-col gap-4 rounded-lg border border-zinc-200 bg-white p-6">
                <h1 className="text-base font-semibold">Log in with email</h1>
                <p className="text-sm text-zinc-500">We'll email you a link that logs you in. No password needed.</p>
                <Form action="/login-links" method="post" className="flex flex-col gap-3" resetOnSuccess>
                    {({ errors, processing }) => (
                        <>
                            <input
                                type="email"
                                name="email"
                                placeholder="you@example.com"
                                autoComplete="email"
                                className="rounded-md border border-zinc-300 px-3 py-2 text-sm"
                            />
                            {errors.email && <p className="text-sm text-red-600">{errors.email}</p>}
                            <button
                                type="submit"
                                disabled={processing}
                                className="rounded-md bg-zinc-900 px-4 py-2 text-sm font-medium text-white disabled:opacity-50"
                            >
                                Email me a login link
                            </button>
                        </>
                    )}
                </Form>
            </section>

            <Form action="/guests" method="post">
                {({ processing }) => (
                    <button
                        type="submit"
                        disabled={processing}
                        className="w-full text-sm text-zinc-600 underline underline-offset-4"
                    >
                        Or start without an email
                    </button>
                )}
            </Form>
        </AppLayout>
    );
}
