export interface SharedProps {
    [key: string]: unknown;
    name: string;
    auth: { user: { name: string; email: string | null } | null };
}
